# us fixes, airways and procedures for flightplan.rs and approachplan.rs, from the faa cifp (public domain).
#   python3 assets/mkcifp.py <FAACIFP18> assets/cifp.tsv.gz
# (an output of - writes the uncompressed tsv to stdout; navdata.rs's tests run it so on
# assets/testdata/cifp_fixture.txt, records cut from the real file, against cifp_fixture.tsv.)
# get it from https://www.faa.gov/air_traffic/flight_info/aeronav/digital_products/cifp/download/
# (the zip links there, like https://aeronav.faa.gov/Upload_313-d/cifp/CIFP_261126.zip, hold FAACIFP18).
# the file is arinc 424-18 (faa cifp readme); columns below are 1-based as in the spec.
# lines are tab separated, as below.
#   C cycle from to                                   the cifp cycle, like 2612, and its effective dates.
#   F ident lat lon                                   a named fix.
#   W airway fix,lat,lon;fix,lat,lon;...              one unbroken airway segment.
#   P airport kind name transition rtype legs         kind D sid, E star, F approach.
#   M airport name legs                               an approach's missed approach, from its first leg.
#   A airport name rtype quals var service path       an approach: final route type (I ils, L loc, R rnav,
#                                                     H rnp...), route qualifiers 1 and 2, the magnetic
#                                                     variation its courses were made true with (east +),
#                                                     the authorized levels of service (lpv;lnav/vnav;lnav),
#                                                     and its fas path point as gpa,tch,lat,lon,ref,channel
#                                                     (the plate's w28a and waas channel) if it has one.
#   L airport ident mhz runway lat lon course gs gslat gslon tch gselev decl cat
#                                                     a localizer used by an approach: true course, glide
#                                                     slope angle and position, its height over the
#                                                     threshold (ft), station declination (east +).
#   R airport runway lat lon elev tch tchsrc dthr len brg width
#                                                     a runway threshold (ltp) at an airport with approaches:
#                                                     elevation, tch (ft) and where it comes from (i ils,
#                                                     r rnav, v vgsi, d default 50), displaced threshold, length
#                                                     and width (ft), magnetic bearing.
# a leg is fix,lat,lon,pt,course,altdesc,alt1,alt2,speed with an empty fix for heading legs.
# approach legs (P kind F and M) go on with
#   desc,turn,navaid,theta,dist,vangle,radius,reflat,reflon,speeddesc
# desc is the four waypoint description columns (40-43) as coded, turn l, r or e, navaid the
# recommended navaid, theta its true radial where the leg ends on one (cr, vr), dist the route or
# hold distance in nm, or minutes after a t (t1.0), vangle the vertical angle in degrees (-3.00),
# radius an rf leg's arc radius or an af leg's dme distance in nm, ref the rf leg's centre fix or the
# navaid an af, cd, vd, fd, cr or vr leg is flown from, speeddesc the speed limit's + - or @, and,
# only where it is not the airport's, the variation the leg's course was made true with (a vor's
# station declination, for a leg on one of its radials).
# courses are true, made from the airport's magnetic variation (or that vor's declination);
# approach courses keep a tenth.
import datetime, gzip, re, sys

src, out = sys.argv[1], sys.argv[2]
# (records are fixed-width: a line ending of \r\n, as a windows checkout may have, is not part of one.)
lines_in = [l.rstrip('\r\n') for l in open(src, encoding='latin-1', newline='')]
# the faa's own areas: usa (the lower 48), can (alaska), pac (hawaii, guam, the northern marianas and
# the pacific islands), lam (puerto rico and the virgin islands) and spa (american samoa). the file's
# eeu records are oceanic waypoints off russia, and its blank-area ones grid points: left out.
AREAS = ('SUSA', 'SCAN', 'SPAC', 'SLAM', 'SSPA')
recs = [l for l in lines_in if l[:4] in AREAS]

def f(r, a, b):
    return r[a - 1:b].strip()

def latlon(s):
    # N37363403W122225483.
    if len(s) < 19 or s[0] not in 'NS' or s[9] not in 'EW':
        return None
    try:
        la = int(s[1:3]) + int(s[3:5]) / 60 + int(s[5:9]) / 360000
        lo = int(s[10:13]) + int(s[13:15]) / 60 + int(s[15:19]) / 360000
    except ValueError:
        return None
    return (-la if s[0] == 'S' else la, -lo if s[9] == 'W' else lo)

def var(s):
    # E0140 is 14.0 east.
    try:
        v = int(s[1:5]) / 10
    except ValueError:
        return 0.0
    return -v if s[:1] == 'W' else v

def num(s, scale=1.0):
    try:
        return int(s) * scale
    except ValueError:
        return None

def g(v, fmt='%.1f'):
    # a number without trailing zeros, empty for none.
    if v is None:
        return ''
    s = fmt % v
    return s.rstrip('0').rstrip('.') if '.' in s else s

# the cycle, from the header: HDR01 ... 2612 and HDR04 ... VOLUME 2612  EFFECTIVE 26 NOV 2026.
cycle = None
for l in lines_in[:10]:
    m = re.search(r'VOLUME (\d{4})\s+EFFECTIVE (\d{1,2} [A-Z]{3} \d{4})', l)
    if m:
        d = datetime.datetime.strptime(m.group(2).title(), '%d %b %Y').date()
        # every cycle runs 28 days.
        cycle = (m.group(1), d.isoformat(), (d + datetime.timedelta(days=28)).isoformat())

# fix tables, keyed the way the legs point at them.
enrt = {}      # (ident, icao) for EA.
term = {}      # (airport, ident) for PC, PN and PG.
vhf = {}       # (ident, icao) for D.
vordec = {}    # (ident, icao) for a vor's station declination.
ndb = {}       # (ident, icao) for DB.
locs = {}      # (airport, ident) for PI: the localizer antenna.
apvar = {}
appos = {}
for r in recs:
    sec, sub = r[4], r[5]
    # fix records carry their continuation number in column 22.
    if sec == 'E' and sub == 'A' and r[21] == '0':
        p = latlon(r[32:51])
        if p:
            enrt[(f(r, 14, 18), f(r, 20, 21))] = p
    elif sec == 'D' and r[21] == '0':
        p = latlon(r[32:51]) or latlon(r[55:74])
        if p:
            (ndb if sub == 'B' else vhf)[(f(r, 14, 17), f(r, 20, 21))] = p
        # a vor's radials are its own: magnetic by its station declination (5.66), not the local variation.
        if sub == ' ' and r[27] == 'V' and r[74] in 'EW':
            vordec[(f(r, 14, 17), f(r, 20, 21))] = var(r[74:79])
    elif sec == 'P' and r[21] == '0':
        apt, sub = f(r, 7, 10), r[12]
        if sub in 'CNG':
            p = latlon(r[32:51])
            if p:
                term[(apt, f(r, 14, 18))] = p
        elif sub == 'A':
            apvar[apt] = var(r[51:56])
            appos[apt] = latlon(r[32:51])
        elif sub == 'I':
            p = latlon(r[32:51])
            if p:
                locs[(apt, f(r, 14, 17))] = p

# a fix in a neighbour's terminal area: the one of that name nearest the airport.
by_name = {}
for (a, ident), p in list(term.items()) + [((None, k[0]), p) for k, p in enrt.items()]:
    by_name.setdefault(ident, []).append(p)

def nearest(apt, ident):
    c = appos.get(apt)
    ps = by_name.get(ident)
    if not c or not ps:
        return None
    p = min(ps, key=lambda q: (q[0] - c[0]) ** 2 + (q[1] - c[1]) ** 2)
    return p if abs(p[0] - c[0]) + abs(p[1] - c[1]) < 3 else None

def fix(apt, ident, icao, sec, sub):
    if not ident:
        return None
    return own(apt, ident, icao, sec, sub) or nearest(apt, ident)

def own(apt, ident, icao, sec, sub):
    if sec == 'P':
        if sub == 'I':
            return locs.get((apt, ident))
        # this file has no pn records: terminal ndbs are db ones.
        return term.get((apt, ident)) or (ndb.get((ident, icao)) if sub == 'N' else None)
    if sec == 'E':
        return enrt.get((ident, icao))
    if sec == 'D':
        return (ndb if sub == 'B' else vhf).get((ident, icao))
    return term.get((apt, ident)) or enrt.get((ident, icao))

lines = []
if cycle:
    lines.append('C\t%s\t%s\t%s' % cycle)
seen = set()
for (ident, _), p in enrt.items():
    k = (ident, round(p[0], 2), round(p[1], 2))
    if k not in seen:
        seen.add(k)
        lines.append('F\t%s\t%.5f\t%.5f' % (ident, p[0], p[1]))
for (apt, ident), p in term.items():
    if ident.startswith('RW'):
        continue
    k = (ident, round(p[0], 2), round(p[1], 2))
    if k not in seen:
        seen.add(k)
        lines.append('F\t%s\t%.5f\t%.5f' % (ident, p[0], p[1]))

# airways, split where a segment ends.
seg, name = [], None
def flush():
    if name and len(seg) > 1:
        lines.append('W\t%s\t%s' % (name, ';'.join('%s,%.4f,%.4f' % s for s in seg)))
for r in recs:
    if r[4] != 'E' or r[5] != 'R' or r[38] != '0':
        continue
    n = f(r, 14, 18)
    if n != name:
        flush()
        seg, name = [], n
    ident = f(r, 30, 34)
    p = fix('', ident, f(r, 35, 36), r[36], r[37])
    if p:
        seg.append((ident, p[0], p[1]))
    # e in the second description column ends a continuous airway.
    if r[40] == 'E':
        flush()
        seg = []
flush()

# procedures.
alt = lambda s: s.replace('FL', '') + '00' if s.startswith('FL') else s.lstrip('0')
# legs that end on a distance or radial from their navaid, or fly an arc round it.
NAV_REF = ('AF', 'CD', 'VD', 'FD', 'CR', 'VR')
procs = {}
order = []
service = {}   # (apt, name) to its levels of service, from the 2w continuation of the faf.
dropped = 0
for r in recs:
    if r[4] != 'P' or r[12] not in 'DEF':
        continue
    apt, kind = f(r, 7, 10), r[12]
    name, rtype, trans = f(r, 14, 19), r[19], f(r, 21, 25)
    # procedure data continuation (4.1.9.5): which levels of service are authorized.
    if kind == 'F' and r[38] == '2' and r[39] == 'W':
        los = [f(r, a + 1, a + 10) for a in (41, 52, 63) if r[a - 1] == 'A' and f(r, a + 1, a + 10)]
        service[(apt, name)] = ';'.join(los)
        continue
    if r[38] not in '01':
        continue
    key = (apt, kind, name, trans, rtype)
    if key not in procs:
        procs[key] = {'legs': [], 'missed': [], 'm': False, 'q': r[118:120], 'last': None}
        order.append(key)
    pr = procs[key]
    # the missed approach starts at the first leg flagged m in description column 42.
    if kind == 'F' and r[41] == 'M':
        pr['m'] = True
    ident = f(r, 30, 34)
    p = fix(apt, ident, f(r, 35, 36), r[36], r[37])
    pt = f(r, 48, 49)
    # a leg to a fix that is not in the file is left out.
    if ident and not p and pt not in ('VA', 'VM', 'VI', 'VD', 'VR', 'CA', 'CI', 'CD', 'CR'):
        dropped += kind == 'F'
        continue
    v = apvar.get(apt, 0.0)
    crs = f(r, 71, 74)
    # an approach leg on a vor's radial (its recommended navaid is a vor) is made true with
    # that vor's declination, as charted: kccr's cf legs on the ccr r-011 and r-044 (declination
    # 17e, the airport's variation 13e), ksfo's missed approach on the sfo r-281. a hold with no
    # navaid of its own on the same line as the leg into its fix keeps that leg's.
    vv = v
    if kind == 'F':
        nav0, navsec0 = f(r, 51, 54), r[78:80]
        last = pr['last']
        if navsec0 == 'D ' and (nav0, f(r, 55, 56)) in vordec:
            vv = vordec[(nav0, f(r, 55, 56))]
        elif pt == 'TF' and name[0] not in 'RHP' and r[36:38] == 'D ' and (ident, f(r, 35, 36)) in vordec:
            # a conventional approach's track to a vor is charted as that vor's radial: kccr's
            # colli to ccr, charted 352 (declination 17e), not 356 (the airport's 13e).
            vv = vordec[(ident, f(r, 35, 36))]
        elif pt in ('HM', 'HF', 'HA') and not nav0 and last and last[0] == ident and crs.isdigit():
            if abs((int(crs) / 10 - last[1] + 90) % 180 - 90) < 2:
                vv = last[2]
    try:
        mcrs = int(crs) / 10 if crs and 'T' not in crs else None
        crs = ('%.1f' if kind == 'F' else '%.0f') % ((mcrs + vv) % 360) if mcrs is not None else ''
        crs = crs[:-2] if crs.endswith('.0') else crs
    except ValueError:
        mcrs, crs = None, ''
    if kind == 'F':
        pr['last'] = (ident, mcrs, vv) if mcrs is not None else None
    leg = [ident if p else '', '%.5f' % p[0] if p else '', '%.5f' % p[1] if p else '', pt, crs, r[82].strip(), alt(f(r, 85, 89)), alt(f(r, 90, 94)), f(r, 100, 102).lstrip('0')]
    if kind == 'F':
        nav, navsec = f(r, 51, 54), r[78:80]
        theta = num(f(r, 63, 66), 0.1) if pt in ('CR', 'VR') else None
        theta = (theta + vv) % 360 if theta is not None else None
        d = f(r, 75, 78)
        dist = ('T' + g(num(d[1:], 0.1))) if d.startswith('T') else g(num(d, 0.1))
        va = g(num(f(r, 103, 106), 0.01), '%.2f')
        radius, ref = None, None
        if pt == 'RF':
            radius = num(f(r, 57, 62), 0.001)
            ref = fix(apt, f(r, 107, 111), f(r, 113, 114), r[114], r[115])
        elif pt in NAV_REF and nav:
            ref = own(apt, nav, f(r, 55, 56), navsec[0], navsec[1])
            if pt == 'AF':
                radius = num(f(r, 67, 70), 0.1)
        leg += [r[39:43].rstrip(), r[43].strip(), nav, g(theta), dist, va, g(radius, '%.3f'),
                '%.5f' % ref[0] if ref else '', '%.5f' % ref[1] if ref else '', r[117].strip()]
        if vv != v:
            leg.append(g(vv))
    (pr['missed'] if pr['m'] else pr['legs']).append(','.join(leg))

# path points (4.1.28): the fas data block's glide path angle, tch, threshold, reference path
# ident and, from the continuation (4.1.28.2), the sbas channel the plate prints.
paths, channels = {}, {}
for r in recs:
    if r[4] != 'P' or r[12] != 'P':
        continue
    key = (f(r, 7, 10), f(r, 14, 19))
    if r[26] == '2':
        channels[key] = f(r, 57, 61)
    elif r[26] == '1':
        gpa = num(f(r, 67, 70), 0.01)
        tch = num(f(r, 103, 108), 0.1 if r[108] == 'F' else 0.01 / 0.3048)
        lt = re.match(r'([NS])(\d\d)(\d\d)(\d{6})([EW])(\d{3})(\d\d)(\d{6})', r[37:60])
        if lt and gpa is not None and tch is not None:
            # seconds to ten thousandths here.
            la = int(lt[2]) + int(lt[3]) / 60 + int(lt[4]) / 36000000
            lo = int(lt[6]) + int(lt[7]) / 60 + int(lt[8]) / 36000000
            la, lo = (-la if lt[1] == 'S' else la), (-lo if lt[5] == 'W' else lo)
            paths[key] = '%s,%s,%.6f,%.6f,%s' % (g(gpa, '%.2f'), g(tch), la, lo, f(r, 33, 36))
paths = {k: v + ',' + channels.get(k, '') for k, v in paths.items()}

apts_with_apps = set()
for key in order:
    pr = procs[key]
    if pr['legs']:
        apt, kind, name, trans, rtype = key
        lines.append('P\t%s\t%s\t%s\t%s\t%s\t%s' % (apt, kind, name, trans, rtype, ';'.join(pr['legs'])))
        if kind == 'F' and rtype != 'A':
            apts_with_apps.add(apt)
            lines.append('A\t%s\t%s\t%s\t%s\t%s\t%s\t%s' % (apt, name, rtype, pr['q'].strip(), g(apvar.get(apt, 0.0)), service.get((apt, name), ''), paths.get((apt, name), '')))
            if pr['missed']:
                lines.append('M\t%s\t%s\t%s' % (apt, name, ';'.join(pr['missed'])))

# localizers (4.1.11.1) and runways (4.1.10.1) at airports with approaches.
used_locs = set()
for key in order:
    for l in procs[key]['legs'] + procs[key]['missed']:
        x = l.split(',')
        if key[1] == 'F' and len(x) > 11 and x[11]:
            used_locs.add((key[0], x[11]))
for r in recs:
    if r[4] != 'P' or r[21] != '0':
        continue
    apt, sub = f(r, 7, 10), r[12]
    if sub == 'I' and (apt, f(r, 14, 17)) in used_locs:
        p = latlon(r[32:51])
        gs = latlon(r[55:74])
        dec = var(r[90:95])
        brg = f(r, 52, 55)
        brg = (int(brg[:3]) if brg.endswith('T') else (num(brg, 0.1) or 0) + dec) % 360 if brg else None
        lines.append('L\t' + '\t'.join([apt, f(r, 14, 17), g(num(f(r, 23, 27), 0.01), '%.2f'), f(r, 30, 32), '%.6f' % p[0] if p else '', '%.6f' % p[1] if p else '',
                                        g(brg), g(num(f(r, 88, 90), 0.01), '%.2f'), '%.6f' % gs[0] if gs else '', '%.6f' % gs[1] if gs else '',
                                        f(r, 96, 97).lstrip('0'), f(r, 98, 102).lstrip('0'), g(dec), r[17].strip()]))
    elif sub == 'G' and apt in apts_with_apps:
        p = latlon(r[32:51])
        if p:
            lines.append('R\t' + '\t'.join([apt, f(r, 16, 18), '%.6f' % p[0], '%.6f' % p[1], f(r, 67, 71).lstrip('0') or '0', f(r, 76, 77).lstrip('0'), r[80].strip(),
                                            f(r, 72, 75).lstrip('0'), f(r, 23, 27).lstrip('0'), g(num(f(r, 28, 31), 0.1)), f(r, 78, 80).lstrip('0')]))

data = ('\n'.join(lines) + '\n').encode('utf-8')
# - writes the tsv itself to stdout, for navdata.rs's test against assets/testdata.
if out == '-':
    sys.stdout.buffer.write(data)
else:
    open(out, 'wb').write(gzip.compress(data, 9, mtime=0))
count = lambda c: sum(1 for l in lines if l[0] == c)
print(file=sys.stderr if out == '-' else sys.stdout, *(count('F'), 'fixes', count('W'), 'airway segments', count('P'), 'procedure routes', count('A'), 'approaches', count('M'), 'missed approaches',
      count('L'), 'localizers', count('R'), 'runways', dropped, 'approach legs dropped for an unknown fix', len(data), 'bytes raw', 'cycle', cycle))
