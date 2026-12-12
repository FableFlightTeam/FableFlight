#!/usr/bin/env python3
"""Packs the world's chimneys and cooling towers from OpenStreetMap into
assets/stacks.bin.gz, which src/smoke.rs reads (the steam and smoke plumes
over them, and a stack drawn where the map has no outline for one).

Data © OpenStreetMap contributors, under the Open Database License (ODbL):
every object tagged man_made=chimney or man_made=cooling_tower, and those
tagged tower:type=chimney / cooling or building=chimney / cooling_tower.
QLever's OpenStreetMap endpoint (https://qlever.dev/api/osm-planet)
answers both questions for the whole planet in seconds; save the answers
as tab-separated values:

    PREFIX osmkey: <https://www.openstreetmap.org/wiki/Key:>
    SELECT ?osm ?k ?v WHERE {
      { ?osm osmkey:man_made "chimney" } UNION { ?osm osmkey:man_made "cooling_tower" }
      UNION { ?osm osmkey:tower:type "cooling" } UNION { ?osm osmkey:tower:type "chimney" }
      UNION { ?osm osmkey:building "cooling_tower" } UNION { ?osm osmkey:building "chimney" }
      ?osm ?k ?v .
      FILTER(?k IN (osmkey:man_made, osmkey:tower:type, osmkey:building, osmkey:height,
                    osmkey:disused, osmkey:abandoned, osmkey:historic, osmkey:ruins,
                    osmkey:operational_status, osmkey:tower:construction, osmkey:cooling_tower,
                    osmkey:disused:man_made, osmkey:abandoned:man_made, osmkey:end_date,
                    osmkey:demolished, osmkey:building:part, osmkey:material, osmkey:colour,
                    osmkey:diameter, osmkey:location, osmkey:power, osmkey:plant:source))
    }                                                          -> tags.tsv

    PREFIX osmkey: <https://www.openstreetmap.org/wiki/Key:>
    PREFIX geo: <http://www.opengis.net/ont/geosparql#>
    SELECT ?osm ?wkt WHERE {
      (the same six alternatives)
      ?osm geo:hasGeometry/geo:asWKT ?wkt .
    }                                                          -> geom.tsv

    curl -sSL --post301 -H 'Accept: text/tab-separated-values' \
        --data-urlencode query@tags.sparql https://qlever.dev/api/osm-planet -o tags.tsv
    (the same for geom.sparql -> geom.tsv)
    python3 assets/mkstacks.py tags.tsv geom.tsv [assets/stacks.bin.gz]

What each one gets:

- Its kind: a chimney; a natural-draught cooling tower (the big
  hyperboloid shells of power stations: tagged tower:construction=
  hyperboloid, or a round outline 30 m or more across, or 60 m or more
  tall);
  or a mechanical-draught cooling tower (the low boxes of fans on
  factories and power stations: the rest).
- Its height from `height` (0 when not tagged: the game estimates it), the
  outline's radius where it is mapped as one (the mean distance of its
  vertices from the middle), and the material where tagged.
- Flags: 1 mapped as an outline that the map's building layer draws (a
  building or building:part tag), so the game does not draw a stack of its
  own there; 2 out of use (disused, abandoned, a ruin, historic or tagged
  with an end date): it stands but nothing comes out of it.

Things demolished are left out.

Format, little-endian, gzip:
  "FFST" u32 version (1), u32 n_cells
  per cell (1 x 1 degree): i16 lat floor, i16 lon floor, u32 count
  then the stacks, cell by cell, each 8 bytes:
      u16 lat, u16 lon (within the cell, 1/65536 degree)
      u8 kind (low 2 bits: 0 chimney, 1 natural-draught cooling tower,
         2 mechanical-draught cooling tower) | flags << 2
      u8 height (m, 0 unknown; 255 for 255 m or more)
      u8 the outline's radius (1/2 m, 0 a point; 255 for 127.5 m or more)
      u8 material: 0 not tagged, 1 brick, 2 concrete, 3 steel or metal
"""

import csv
import gzip
import math
import re
import struct
import sys
from collections import defaultdict

csv.field_size_limit(1 << 30)
NUM = re.compile(r"[-+]?\d+(?:[.,]\d+)?")


def metres(s):
    if not s:
        return None
    m = NUM.search(s)
    if not m:
        return None
    try:
        v = float(m.group(0).replace(",", "."))
    except ValueError:
        return None
    if v <= 0:
        return None
    if "ft" in s or "'" in s:
        v *= 0.3048
    return v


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
            nums = [float(x) for x in re.findall(r"-?\d+(?:\.\d+)?(?:[eE][-+]?\d+)?", row[1])]
            if len(nums) < 2:
                continue
            xs, ys = nums[0::2], nums[1::2]
            n = min(len(xs), len(ys))
            # (A closed ring repeats its first vertex: leave it out of the mean.)
            if n > 3 and xs[0] == xs[n - 1] and ys[0] == ys[n - 1]:
                n -= 1
            la, lo = sum(ys[:n]) / n, sum(xs[:n]) / n
            k = math.cos(math.radians(la))
            ds = [math.hypot((y - la) * 111.2e3, (x - lo) * 111.2e3 * k) for x, y in zip(xs[:n], ys[:n])]
            r = sum(ds) / n if n > 2 else 0.0
            # How round it is: the nearest vertex against the farthest (1 a circle, 0.7 a square).
            round_ = min(ds) / max(ds) if n > 2 and max(ds) > 0 else 0.0
            out[row[0]] = (la, lo, r, round_)
    return out


def material(t):
    m = (t.get("material") or "").lower()
    if "brick" in m or "stone" in m or "masonry" in m:
        return 1
    if "concrete" in m or "reinforced" in m:
        return 2
    if "steel" in m or "metal" in m or "iron" in m:
        return 3
    return 0


def main():
    tags = read_tags(sys.argv[1])
    geom = read_geom(sys.argv[2])
    out_path = sys.argv[3] if len(sys.argv) > 3 else "assets/stacks.bin.gz"
    cells = defaultdict(list)
    counts = defaultdict(int)
    for osm, t in tags.items():
        if osm not in geom:
            continue
        if t.get("demolished") or t.get("building") == "demolished":
            counts["demolished"] += 1
            continue
        lat, lon, r, round_ = geom[osm]
        mm, tt, bb = t.get("man_made"), t.get("tower:type"), t.get("building")
        cooling = mm == "cooling_tower" or tt == "cooling" or bb == "cooling_tower"
        chimney = mm == "chimney" or tt == "chimney" or bb == "chimney"
        if not cooling and not chimney:
            continue
        h = metres(t.get("height"))
        if h is not None and h > 600:
            h = None
        point = osm.split("/")[-2] == "node" or r < 0.5
        if point:
            r = 0.0
        if cooling:
            hyper = (t.get("tower:construction") or "").startswith("hyperbol")
            # (A bank of fans is a long box; a shell is round.)
            kind = 1 if hyper or (r >= 15.0 and round_ > 0.8) or (h or 0) >= 60.0 else 2
        else:
            kind = 0
            # (An outline round a whole works says nothing of the stack's size.)
            if r > 25.0:
                r = 0.0
        flags = 0
        if not point and (bb or t.get("building:part")):
            flags |= 1
        dead = any(t.get(k) not in (None, "no") for k in ("disused", "abandoned", "ruins", "historic", "end_date", "disused:man_made", "abandoned:man_made"))
        if (t.get("operational_status") or "") in ("closed", "decommissioned", "abandoned", "disused", "out_of_service"):
            dead = True
        if dead:
            flags |= 2
        counts[("chimney", "natural-draught cooling tower", "mechanical cooling tower")[kind] + (" (out of use)" if dead else "")] += 1
        b = struct.pack("<BBBB", kind | (flags << 2), int(min(255, round(h))) if h else 0, int(min(255, round(r * 2))), material(t))
        fla, flo = math.floor(lat), math.floor(lon)
        q = lambda v, f: min(65535, int((v - f) * 65536))
        cells[(fla, flo)].append(struct.pack("<HH", q(lat, fla), q(lon, flo)) + b)
    out = bytearray(b"FFST" + struct.pack("<II", 1, len(cells)))
    keys = sorted(cells)
    for k in keys:
        out += struct.pack("<hhI", k[0], k[1], len(cells[k]))
    n = 0
    for k in keys:
        for r in cells[k]:
            out += r
            n += 1
    with gzip.open(out_path, "wb", 9) as f:
        f.write(bytes(out))
    print(f"{n} stacks in {len(cells)} cells, {len(out)} bytes -> {out_path}")
    for k in sorted(counts):
        print(f"  {k}: {counts[k]}")


if __name__ == "__main__":
    main()
