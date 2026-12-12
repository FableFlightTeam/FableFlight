"""A350 livery UV islands, expressed in pixels from the atlas's top left."""
SIZE = 4096
BODY_SCALE = 59
BODY_TOP = (64, 720)
FIN_X, FIN_Y, FIN_SCALE = 80, 1420, 52
COWL_X, COWL_Y = 1150, 1450


def coordinates(name, pos, right, underside):
    x, y, z = pos
    d, h = 30.93 - y, z + 5
    if name in ("fuselage", "nose section", "radome", "tail cone", "door 1L") or "gear door" in name:
        u = (67 - d if right else d) * BODY_SCALE + 60
        v = BODY_TOP[right] + (9 - h) * BODY_SCALE
    elif name in ("fin", "rudder"):
        u = FIN_X + (d - 50) * FIN_SCALE
        v = FIN_Y + (18 - h) * FIN_SCALE
    elif "nacelle" in name or "reverser" in name:
        u = COWL_X + (d - 21) * 65
        v = COWL_Y + (8 - h) * 45
    else:
        # Separate dorsal and ventral planforms; both sides of the wing and
        # tailplane keep their original panel, slat and access hatch detail.
        u = (2048 if underside else 0) + (33 + (-x if underside else x)) / 66 * 2048
        v = 2048 + (d + 0.8) / 68.4 * 2048
    return (u / SIZE, 1 - v / SIZE)
