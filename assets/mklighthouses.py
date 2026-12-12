#!/usr/bin/env python3
"""Packs the world's lighthouses and their lights from OpenStreetMap into
assets/lighthouses.bin.gz, which src/lighthouses.rs reads.

Data © OpenStreetMap contributors, under the Open Database License (ODbL):
every object tagged man_made=lighthouse, and every seamark:type=light_major
(the major lights, which are often mapped as a node of their own beside or
inside the lighthouse's outline). QLever's OpenStreetMap endpoint
(https://qlever.dev/api/osm-planet) answers both questions for the whole
planet in seconds; save the answers as tab-separated values:

    PREFIX osmkey: <https://www.openstreetmap.org/wiki/Key:>
    SELECT ?osm ?k ?v WHERE {
      { ?osm osmkey:man_made "lighthouse" } UNION { ?osm osmkey:seamark:type "light_major" }
      ?osm ?k ?v .
      FILTER(STRSTARTS(STR(?k), "https://www.openstreetmap.org/wiki/Key:"))
    }                                                          -> tags.tsv

    PREFIX osmkey: <https://www.openstreetmap.org/wiki/Key:>
    PREFIX geo: <http://www.opengis.net/ont/geosparql#>
    SELECT ?osm ?wkt WHERE {
      { ?osm osmkey:man_made "lighthouse" } UNION { ?osm osmkey:seamark:type "light_major" }
      ?osm geo:hasGeometry/geo:asWKT ?wkt .
    }                                                          -> geom.tsv

    curl -sSL --post301 -H 'Accept: text/tab-separated-values' \
        --data-urlencode query@tags.sparql https://qlever.dev/api/osm-planet -o tags.tsv
    (the same for geom.sparql -> geom.tsv)
    python3 assets/mklighthouses.py tags.tsv geom.tsv [assets/lighthouses.bin.gz]

What each one gets:

- Its light, from the seamark:light:* tags (IHO S-57 as OpenSeaMap maps
  them): the character (F, Fl, LFl, Oc, Iso, Q, VQ, IQ, Mo, Al.*), the
  group ("2", "2+1"), the period, the colour(s), the nominal range (nm),
  and the sectors (seamark:light:N:sector_start / sector_end / colour /
  range: true bearings *from seaward*, i.e. as seen from a ship looking at
  the light). A man_made=lighthouse without light tags takes those of a
  light_major node within 120 m (and that node is not packed again).
  Numbered lights of the same rhythm are one light with sectors; others
  (a second, all-round light of another rhythm on the same tower) are
  packed as lights of their own, up to four. The rhythm is packed as a list of on and
  off times: from the seamark:light:sequence tag where it has one that
  adds up to the period ("0.5+(4.5)": 0.5 s light, 4.5 s dark), else built
  from the character, group and period with the IALA conventions (a flash
  well under the eclipse, a long flash of 2 s, an occulting light's short
  eclipses, isophase half and half, quick at 60 and very quick at 120 a
  minute, Morse at 0.5 s a dot): those durations are typical, not the
  light's own. A lighthouse with no light tags anywhere is packed with
  no lights and flag 8: OpenStreetMap does not say whether it is in
  service or what its light is (src/lighthouses.rs gives those a generic,
  dimmer white flash, made up); one tagged disused, extinguished or a ruin
  gets flag 16 and stays dark.
- Its tower: the height from `height` or seamark:landmark:height, else
  estimated (0 packed: the game sizes it from the focal height or the
  range); the paint from seamark:landmark:colour / colour_pattern,
  building:colour or colour where tagged, else plain white (an assumption,
  the commonest). Tagged bands are packed as two colours.

Format, little-endian, gzip:
  "FFLH" u32 version (1), u32 n_cells
  per cell (1 x 1 degree): i16 lat floor, i16 lon floor, u32 count
  then the lighthouses, cell by cell, each:
      u16 lat, u16 lon (within the cell, 1/65536 degree)
      u8 tower height (m, 0 unknown), u8 focal height (m above the sea, 0 unknown)
      u8 paint: low nibble the body colour, high nibble the band colour (0 none)
      u8 flags: 1 rhythm from the sequence tag, 2 paint from the tags,
                4 light_major only (no man_made=lighthouse), 8 no light
                tags at all (the game may show a generic light), 16 tagged
                disused, extinguished or a ruin (dark)
      u8 the outline's radius where it is mapped as one (1/10 m, 0 a point,
         or an outline too big to be the tower's own)
      u8 n_lights (0 = unlit), then each light:
          u8 range (nm), u8 colour, u8 n_steps (0 = fixed), u8 n_sectors (0 = all round)
          n_steps x u16: duration in 1/10 s (low 12 bits), colour (high 4
                         bits, 0 = dark; 15 = the sector's colour)
          n_sectors x (u16 start, u16 end in 1/10 degree, u8 colour, u8 range nm)
  Colours: 1 white, 2 red, 3 green, 4 yellow, 5 blue, 6 orange, 7 violet,
           8 black, 9 grey, 10 brown.
"""

import csv
import gzip
import math
import re
import struct
import sys
from collections import defaultdict

csv.field_size_limit(1 << 30)

COLOURS = {"white": 1, "red": 2, "green": 3, "yellow": 4, "blue": 5, "orange": 6, "amber": 6, "violet": 7,
           "black": 8, "grey": 9, "gray": 9, "brown": 10, "lightyellow": 4, "beige": 1}
LIT = 15
NUM = re.compile(r"[-+]?\d+(?:[.,]\d+)?")


def num(s):
    if not s:
        return None
    m = NUM.search(s)
    if not m:
        return None
    try:
        return float(m.group(0).replace(",", "."))
    except ValueError:
        return None


def metres(s):
    v = num(s)
    if v is None or v <= 0:
        return None
    if "ft" in s or "'" in s:
        v *= 0.3048
    return v


def colour_list(s):
    if not s:
        return []
    out = []
    for p in re.split(r"[;,/\- ]+", s.lower()):
        p = p.strip()
        if p.startswith("#") and len(p) == 7:
            r, g, b = int(p[1:3], 16), int(p[3:5], 16), int(p[5:7], 16)
            out.append(1 if min(r, g, b) > 180 else 2 if r > 2 * max(g, b) else 9)
        elif p in COLOURS:
            out.append(COLOURS[p])
    return out


def unquote(v):
    v = v.strip()
    if v.startswith('"'):
        end = v.rfind('"')
        v = v[1:end]
        v = v.replace('\\"', '"').replace("\\\\", "\\")
    return v


def read_tags(path):
    objs = defaultdict(dict)
    with open(path, newline="") as f:
        r = csv.reader(f, delimiter="\t", quoting=csv.QUOTE_NONE)
        next(r)
        for row in r:
            if len(row) < 3:
                continue
            osm, k, v = row[0], row[1], row[2]
            k = k.strip("<>").rsplit("Key:", 1)[-1]
            objs[osm][k] = unquote(v)
    return objs


def read_geom(path):
    out = {}
    with open(path, newline="") as f:
        r = csv.reader(f, delimiter="\t", quoting=csv.QUOTE_NONE)
        next(r)
        for row in r:
            if len(row) < 2:
                continue
            nums = [float(x) for x in re.findall(r"-?\d+(?:\.\d+)?", row[1])]
            if len(nums) < 2:
                continue
            xs, ys = nums[0::2], nums[1::2]
            n = min(len(xs), len(ys))
            la, lo = sum(ys[:n]) / n, sum(xs[:n]) / n
            # An outline's size: its mean distance from the middle (m).
            k = math.cos(math.radians(la))
            r = sum(math.hypot((y - la) * 111e3, (x - lo) * 111e3 * k) for x, y in zip(xs[:n], ys[:n])) / n if n > 2 else 0.0
            out[row[0]] = (la, lo, r)
    return out


# --------------------------------------------------------------- the rhythm

def parse_sequence(s):
    """'0.5+(4.5)+...' -> [(on, secs)...], None if it does not read."""
    steps = []
    for tok in re.split(r"[+,]", s.replace(" ", "")):
        if not tok:
            continue
        dark = tok.startswith("(") or tok.endswith(")")
        v = num(tok)
        if v is None or v < 0:
            return None
        steps.append((not dark, v))
    if not steps or not any(on for on, _ in steps) or not any(not on for on, _ in steps):
        return None
    # Merge neighbours of the same kind.
    out = []
    for on, v in steps:
        if out and out[-1][0] == on:
            out[-1] = (on, out[-1][1] + v)
        else:
            out.append((on, v))
    return out


def groups(g):
    """'2+1' -> [2, 1]; '' -> [1]."""
    if not g:
        return [1]
    out = [int(x) for x in re.findall(r"\d+", g)]
    return [max(1, min(x, 12)) for x in out] or [1]


MORSE = {"A": ".-", "B": "-...", "C": "-.-.", "D": "-..", "E": ".", "F": "..-.", "G": "--.", "H": "....", "I": "..",
         "K": "-.-", "N": "-.", "O": "---", "R": ".-.", "S": "...", "T": "-", "U": "..-", "W": ".--", "X": "-..-", "Y": "-.--"}


def synth(char, group, period):
    """A rhythm from the character (IALA conventions, typical durations)."""
    c = (char or "").replace("Al.", "").replace("Al", "").strip(".") or "Fl"
    gs = groups(group) if c != "Mo" else [1]
    n = sum(gs)
    P = period
    if c in ("F", ""):
        return []
    if c == "Mo":
        code = MORSE.get((group or "U").strip().upper()[:1], "..-")
        P = P or 15.0
        steps = []
        for i, ch in enumerate(code):
            steps.append((True, 0.5 if ch == "." else 1.5))
            steps.append((False, 0.5))
        used = sum(v for _, v in steps)
        steps[-1] = (False, max(0.5, P - used + 0.5))
        return steps
    if c in ("Q", "VQ", "IQ", "UQ"):
        cyc = {"Q": 1.0, "VQ": 0.5, "UQ": 0.25, "IQ": 1.0}[c]
        if not P or (n == 1 and c != "IQ" and not group):
            return [(True, cyc * 0.4), (False, cyc * 0.6)]
        k = n if group else max(1, int(P * 0.6 / cyc))
        steps = []
        for _ in range(k):
            steps += [(True, cyc * 0.4), (False, cyc * 0.6)]
        used = cyc * k
        steps[-1] = (False, max(cyc * 0.6, P - used + cyc * 0.6))
        return steps
    if not P:
        return None
    if c == "Iso":
        return [(True, P / 2), (False, P / 2)]
    if c == "Oc":
        # Eclipses short, light longer than dark.
        e = min(1.0, P * 0.2 / n)
        gap = min(1.0, P * 0.12)
        steps = []
        for k, g in enumerate(gs):
            for i in range(g):
                steps.append((False, e))
                steps.append((True, gap))
        used = sum(v for _, v in steps)
        steps[-1] = (True, max(gap, P - used + gap))
        return steps
    # Flashing: a flash, eclipses between the group's flashes, the long eclipse.
    if c == "LFl":
        f = min(2.0, P * 0.3 / n)
    else:
        f = 0.5 if P >= 4.0 else 0.3
        f = min(f, P * 0.25 / n)
    gap = min(1.5, max(0.5, (P - n * f) * 0.25 / max(n, 1)))
    steps = []
    for k, g in enumerate(gs):
        for i in range(g):
            steps.append((True, f))
            steps.append((False, gap))
        if k + 1 < len(gs):
            steps[-1] = (False, gap * 2.0)
    used = sum(v for _, v in steps)
    steps[-1] = (False, max(gap, P - used + steps[-1][1]))
    return steps


def light_of(t, prefix):
    g = lambda k: t.get(prefix + k)
    return {
        "char": g("character"),
        "group": g("group"),
        "period": num(g("period")),
        "seq": g("sequence"),
        "colours": colour_list(g("colour")),
        "range": num(g("range")),
        "height": num(g("height")),
        "start": num(g("sector_start")),
        "end": num(g("sector_end")),
    }


def has_light(t):
    return any(k.startswith("seamark:light:") and (k.endswith("character") or k.endswith("colour")) for k in t)


def rhythm(l, fallback_range):
    """One light's packed rhythm: (range nm, colour, steps, from_sequence)."""
    cols = l["colours"] or [1]
    alternating = "Al" in (l["char"] or "")
    steps = None
    from_seq = False
    if l["seq"]:
        s = parse_sequence(l["seq"])
        if s and (not l["period"] or abs(sum(v for _, v in s) - l["period"]) < 0.25 * l["period"] + 0.2):
            steps, from_seq = s, True
    if steps is None:
        steps = synth(l["char"], l["group"], l["period"])
    if steps is None:
        # A character but no period: the commonest, a flash every 5 s.
        steps = synth(l["char"], l["group"], 5.0)
    return int(min(255, max(1, round(l["range"] or fallback_range)))), cols, alternating, steps, from_seq


def pack_light(t):
    """The lights on it, at most four, each (range nm, colour, steps,
    sectors), and whether a rhythm came from a sequence tag; None if it has
    no light tags. The numbered lights (seamark:light:N:*) that keep the same
    rhythm are one light, its sectors where they have them; the unnumbered
    tags are one more of them (often a summary of the numbered ones, filled
    in from the first numbered light of the same character)."""
    main = light_of(t, "seamark:light:")
    numbered = []
    for i in range(1, 40):
        if f"seamark:light:{i}:colour" in t or f"seamark:light:{i}:character" in t:
            numbered.append(light_of(t, f"seamark:light:{i}:"))
    if main["char"] or main["colours"]:
        for l in numbered:
            if (l["char"] or "") == (main["char"] or l["char"] or ""):
                for k in ("char", "group", "period", "seq", "range"):
                    if main[k] is None:
                        main[k] = l[k]
                break
        everything = [main] + numbered
    else:
        everything = numbered
    if not everything:
        return None
    default_range = 15.0 if t.get("seamark:type") == "light_major" or t.get("man_made") == "lighthouse" else 8.0
    groups_ = []
    for l in everything:
        key = (l["char"] or "", l["group"] or "", l["period"] or 0.0)
        for g in groups_:
            if g[0] == key:
                g[1].append(l)
                break
        else:
            groups_.append((key, [l]))
    out = []
    any_seq = False
    for key, ls in groups_[:4]:
        sectors = [l for l in ls if l["start"] is not None and l["end"] is not None and l["colours"]]
        head = next((l for l in ls if l["seq"]), ls[0])
        head = dict(head)
        head["range"] = max([l["range"] for l in ls if l["range"]] or [default_range])
        if not head["colours"]:
            head["colours"] = next((l["colours"] for l in ls if l["colours"]), [1])
        rng, cols, alternating, steps, from_seq = rhythm(head, default_range)
        any_seq |= from_seq
        out_steps = []
        k = 0
        for on, v in steps:
            if on:
                c = LIT if sectors and not alternating else (cols[k % len(cols)] if alternating else cols[0])
                k += 1
            else:
                c = 0
            out_steps.append(max(1, min(4095, int(round(v * 10)))) | (c << 12))
        out_sec = []
        for l in sectors[:24]:
            a, b = l["start"] % 360.0, l["end"] % 360.0
            out_sec.append((int(round(a * 10)) % 3600, int(round(b * 10)) % 3600, l["colours"][0], int(min(255, l["range"] or rng))))
        out.append((rng, cols[0], out_steps[:64], out_sec))
    return out, any_seq


def paint_of(t):
    """(body, band, from tags)."""
    for kc, kp in (("seamark:landmark:colour", "seamark:landmark:colour_pattern"), ("building:colour", None), ("colour", None)):
        cs = colour_list(t.get(kc))
        if cs:
            if len(cs) >= 2 and cs[0] != cs[1]:
                # Bands: the body is white where white is one of them.
                body, band = (1, cs[1] if cs[0] == 1 else cs[0]) if 1 in cs[:2] else (cs[0], cs[1])
                return body, band, True
            return cs[0], 0, True
    return 1, 0, False


def main():
    tags = read_tags(sys.argv[1])
    geom = read_geom(sys.argv[2])
    out_path = sys.argv[3] if len(sys.argv) > 3 else "assets/lighthouses.bin.gz"
    towers, lights = [], []
    for osm, t in tags.items():
        if osm not in geom:
            continue
        lat, lon, r = geom[osm]
        t = dict(t)
        t["_radius"] = r
        if t.get("man_made") == "lighthouse":
            towers.append((lat, lon, t))
        elif t.get("seamark:type") == "light_major":
            lights.append((lat, lon, t))
    # Index the light_major nodes, to lend their tags to the towers without.
    grid = defaultdict(list)
    for i, (la, lo, _) in enumerate(lights):
        grid[(int(la * 100), int(lo * 100))].append(i)
    used = set()
    recs = []
    lit = unlit = lent = 0
    for la, lo, t in towers:
        t = dict(t)
        flags = 0
        # (The light_major beside it is the same light: it is not packed again.)
        best, bd = None, 120.0
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                for i in grid.get((int(la * 100) + dy, int(lo * 100) + dx), []):
                    l2, o2, _ = lights[i]
                    d = math.hypot((l2 - la) * 111e3, (o2 - lo) * 111e3 * math.cos(math.radians(la)))
                    if d < bd:
                        best, bd = i, d
        if best is not None:
            used.add(best)
            if not has_light(t):
                for k, v in lights[best][2].items():
                    if k.startswith("seamark:light"):
                        t[k] = v
                lent += 1
        recs.append((la, lo, t, flags))
    for i, (la, lo, t) in enumerate(lights):
        if i not in used:
            recs.append((la, lo, t, 4))
    cells = defaultdict(list)
    for la, lo, t, flags in recs:
        if any(t.get(k) in ("yes", "lighthouse") for k in ("disused", "abandoned", "ruins", "demolished")) or t.get("disused:man_made") == "lighthouse" or t.get("seamark:status") in ("extinguished", "not_in_use", "permanently_extinguished"):
            light = None
            flags |= 16
        else:
            light = pack_light(t)
            if light is None:
                flags |= 8
        h = metres(t.get("height")) or metres(t.get("seamark:landmark:height"))
        focal = num(t.get("seamark:light:height")) or num(t.get("seamark:light:1:height"))
        body, band, tagged = paint_of(t)
        if tagged:
            flags |= 2
        if light:
            ls, from_seq = light
            if from_seq:
                flags |= 1
            lit += 1
        else:
            ls = []
            unlit += 1
        r = t.get("_radius", 0.0)
        # (Only a tower's own outline: one drawn round the whole station says nothing of it.)
        r = int(round(r * 10)) if 1.0 <= r <= 12.0 else 0
        b = struct.pack("<BBBBBB", int(min(255, round(h))) if h else 0, int(min(255, max(0, round(focal)))) if focal else 0,
                        (body & 15) | ((band & 15) << 4), flags, r, len(ls))
        for rng, col, steps, secs in ls:
            b += struct.pack("<BBBB", rng, col, len(steps), len(secs))
            b += b"".join(struct.pack("<H", s) for s in steps)
            b += b"".join(struct.pack("<HHBB", *s) for s in secs)
        fla, flo = math.floor(la), math.floor(lo)
        q = lambda v, f: min(65535, int((v - f) * 65536))
        cells[(fla, flo)].append(struct.pack("<HH", q(la, fla), q(lo, flo)) + b)
    out = bytearray(b"FFLH" + struct.pack("<II", 1, len(cells)))
    keys = sorted(cells)
    for k in keys:
        out += struct.pack("<hhI", k[0], k[1], len(cells[k]))
    for k in keys:
        for r in cells[k]:
            out += r
    with gzip.open(out_path, "wb", 9) as f:
        f.write(bytes(out))
    print(f"{len(recs)} lighthouses ({lit} lit, {unlit} unlit, {lent} with a light_major's tags), {len(cells)} cells, {len(out)} bytes -> {out_path}")


if __name__ == "__main__":
    main()
