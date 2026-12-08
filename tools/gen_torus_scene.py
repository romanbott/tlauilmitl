#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.11"
# ///
"""Generate a tlauilmitl scene with a parametric torus made of triangles.

Usage:
    uv run tools/gen_torus_scene.py -o examples/torus.json
    uv run tools/gen_torus_scene.py --major 2.5 --minor 0.6 --segments 96 --tube 32 --plane
"""

from __future__ import annotations

import argparse
import json
import math
import sys

# viridis anchors (every 16th entry of matplotlib's 256-color table).
VIRIDIS = [
    (0.267004, 0.004874, 0.329415),
    (0.282327, 0.094955, 0.417331),
    (0.278826, 0.175490, 0.483397),
    (0.258965, 0.251537, 0.524736),
    (0.229739, 0.322361, 0.545706),
    (0.199430, 0.387607, 0.554642),
    (0.172719, 0.448791, 0.557885),
    (0.149039, 0.508051, 0.557250),
    (0.127568, 0.566949, 0.550556),
    (0.120638, 0.625828, 0.533488),
    (0.157851, 0.683765, 0.501686),
    (0.246070, 0.738910, 0.452024),
    (0.369214, 0.788888, 0.382914),
    (0.515992, 0.831158, 0.294279),
    (0.678489, 0.863742, 0.189503),
    (0.845561, 0.887322, 0.099702),
    (0.993248, 0.906157, 0.143936),
]


def parse_args(argv):
    parser = argparse.ArgumentParser(
        description=__doc__,
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )

    parser.add_argument("--major", type=float, default=2.0, help="major radius (default: 2.0)")
    parser.add_argument("--minor", type=float, default=0.7, help="tube radius (default: 0.7)")
    parser.add_argument(
        "--segments", type=int, default=144, help="segments around the ring (default: 144)"
    )
    parser.add_argument(
        "--tube", type=int, default=48, help="segments around the tube (default: 48)"
    )
    parser.add_argument("--width", type=int, default=400, help="image width")
    parser.add_argument("--height", type=int, default=225, help="image height")
    parser.add_argument("--fov", type=float, default=60.0, help="horizontal fov in degrees")
    parser.add_argument("--plane", action="store_true", help="ground plane under the torus")
    parser.add_argument("-o", "--output", help="output file (default: stdout)")

    return parser.parse_args(argv)


def viridis(t: float) -> list[float]:
    t = min(max(t, 0.0), 1.0)
    position = t * (len(VIRIDIS) - 1)
    index = min(int(position), len(VIRIDIS) - 2)
    fraction = position - index

    low, high = VIRIDIS[index], VIRIDIS[index + 1]
    return [round(lo + (hi - lo) * fraction, 4) for lo, hi in zip(low, high)]


def cross(a, b):
    return (
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    )


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def camera_for(points, width, height, fov, direction):
    """Frame every vertex exactly, then balance the top/bottom margins."""
    norm = math.sqrt(sum(c * c for c in direction))
    u = tuple(c / norm for c in direction)

    forward = tuple(-c for c in u)
    right = cross(forward, (0.0, 1.0, 0.0))
    right_norm = math.sqrt(sum(c * c for c in right))
    right = tuple(c / right_norm for c in right)
    up = cross(right, forward)

    tan_half = math.tan(math.radians(fov) / 2)
    margin = 0.92
    tan_h = tan_half * margin
    tan_v = tan_half * height / width * margin

    xs = [p[0] for p in points]
    ys = [p[1] for p in points]
    zs = [p[2] for p in points]
    center = [(min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2, (min(zs) + max(zs)) / 2]

    distance = 1.0

    for _ in range(4):
        distance = 0.0
        for p in points:
            v = (p[0] - center[0], p[1] - center[1], p[2] - center[2])
            along = dot(v, u)
            distance = max(
                distance,
                abs(dot(v, right)) / tan_h + along,
                abs(dot(v, up)) / tan_v + along,
            )

        top = -math.inf
        bottom = math.inf
        for p in points:
            v = (p[0] - center[0], p[1] - center[1], p[2] - center[2])
            along = dot(v, u)
            slope = dot(v, up) / (distance - along)
            top = max(top, slope)
            bottom = min(bottom, slope)

        shift = (top + bottom) / 2.0 * distance
        center = [c + axis * shift for c, axis in zip(center, up)]

    camera = tuple(round(c + o * distance, 3) for c, o in zip(center, u))
    return camera, center


def build_scene(args):
    major, minor = args.major, args.minor
    us, vs = args.segments, args.tube

    # p(u, v) = ((R + r cos v) cos u, r sin v, (R + r cos v) sin u)
    def point(i, j):
        u = 2.0 * math.pi * i / us
        v = 2.0 * math.pi * j / vs
        radius = major + minor * math.cos(v)
        return (
            round(radius * math.cos(u), 5),
            round(minor * math.sin(v), 5),
            round(radius * math.sin(u), 5),
        )

    grid = [[point(i, j) for i in range(us + 1)] for j in range(vs + 1)]

    objects = []
    for j in range(vs):
        for i in range(us):
            a, b, c, d = grid[j][i], grid[j][i + 1], grid[j + 1][i + 1], grid[j + 1][i]
            for tri in ((a, b, c), (a, c, d)):
                height = (sum(p[1] for p in tri) / 3.0 + minor) / (2.0 * minor)
                objects.append(
                    {
                        "tipo": "triangulo",
                        "vertices": [list(p) for p in tri],
                        "color": viridis(height),
                    }
                )

    if args.plane:
        objects.append(
            {
                "tipo": "plano",
                "punto": [0.0, round(-(minor + 0.1), 4), 0.0],
                "normal": [0.0, 1.0, 0.0],
                "color": [0.5, 0.5, 0.5],
            }
        )

    points = [p for row in grid for p in row]
    camera, center = camera_for(
        points, args.width, args.height, args.fov, direction=(0.5, 0.6, 0.75)
    )

    extent = major + minor
    return {
        "imagen": {"ancho": args.width, "alto": args.height},
        "camara": {
            "posicion": list(camera),
            "mira_a": [round(c, 3) for c in center],
            "fov": args.fov,
        },
        "fondo": [0.02, 0.02, 0.05],
        "luz_ambiental": 0.15,
        "luces": [
            {"posicion": [round(1.3 * extent, 3), round(2.0 * extent, 3), round(1.6 * extent, 3)], "intensidad": 0.9},
            {"posicion": [round(-1.8 * extent, 3), round(1.0 * extent, 3), round(-1.2 * extent, 3)], "intensidad": 0.35},
        ],
        "objetos": objects,
    }


def main(argv):
    args = parse_args(argv)
    scene = build_scene(args)
    text = json.dumps(scene, indent=2)

    if args.output:
        with open(args.output, "w", encoding="utf-8") as handle:
            handle.write(text + "\n")
        print(
            f"{args.output}: torus R={args.major} r={args.minor}, "
            f"{args.segments}x{args.tube} segments, {len(scene['objetos'])} objects, "
            f"{len(text)} bytes",
            file=sys.stderr,
        )
    else:
        print(text)

    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
