#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.11"
# ///
"""Generate a tlauilmitl scene that plots f: R^2 -> R as a triangle mesh.

The domain is a square lattice in the xz plane; the height (y) comes from f
and the per-triangle color comes from f through a viridis colormap.

Usage:
    uv run tools/gen_surface_scene.py --function ripple -o examples/plot_ripple.json
    uv run tools/gen_surface_scene.py -f monkey --resolution 64 --fit 3 --plane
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


def func_gauss(x: float, y: float) -> float:
    return math.exp(-(x * x + y * y) / 0.8)


def func_ripple(x: float, y: float) -> float:
    r = math.hypot(x, y)
    return math.sin(4.0 * r) / (1.0 + x * x + y * y)


def func_saddle(x: float, y: float) -> float:
    return x * x - y * y


def func_monkey(x: float, y: float) -> float:
    return x**3 - 3.0 * x * y * y


def func_eggcrate(x: float, y: float) -> float:
    return math.sin(2.0 * x) * math.cos(2.0 * y)


FUNCTIONS = {
    "gauss": func_gauss,
    "ripple": func_ripple,
    "saddle": func_saddle,
    "monkey": func_monkey,
    "eggcrate": func_eggcrate,
}


def parse_args(argv):
    parser = argparse.ArgumentParser(
        description=__doc__,
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog="functions:\n" + "\n".join(f"  {name}" for name in FUNCTIONS),
    )

    parser.add_argument("-f", "--function", choices=FUNCTIONS, default="gauss")
    parser.add_argument(
        "-n", "--resolution", type=int, default=96, help="lattice cells per side (default: 96)"
    )
    parser.add_argument(
        "--domain", type=float, default=2.5, help="half-width of the plotted square (default: 2.5)"
    )
    parser.add_argument(
        "--fit", type=float, default=2.0, help="vertical size of the plot (default: 2.0)"
    )
    parser.add_argument("--width", type=int, default=400, help="image width")
    parser.add_argument("--height", type=int, default=225, help="image height")
    parser.add_argument("--fov", type=float, default=60.0, help="horizontal fov in degrees")
    parser.add_argument("--plane", action="store_true", help="ground plane under the plot")
    parser.add_argument("-o", "--output", help="output file (default: stdout)")

    return parser.parse_args(argv)


def viridis(t: float) -> list[float]:
    """Linear interpolation over the anchor table."""
    t = min(max(t, 0.0), 1.0)
    position = t * (len(VIRIDIS) - 1)
    index = min(int(position), len(VIRIDIS) - 2)
    fraction = position - index

    low, high = VIRIDIS[index], VIRIDIS[index + 1]
    return [
        round(lo + (hi - lo) * fraction, 4)
        for lo, hi in zip(low, high)
    ]


def cross(a, b):
    return (
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    )


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def camera_for(points, width, height, fov):
    """Place the camera so every mesh vertex projects inside the frame, centered.

    For a camera at `center + u*d`, a vertex `p` projects at screen slopes
    `|lateral| / (d - along)` and `|vertical| / (d - along)`; requiring those
    to fit the half-fov tangents gives a closed-form minimum d per vertex.

    Perspective makes near vertices project lower than far ones project high,
    so the look-at target is then nudged along the camera-up axis (which
    leaves lateral/along offsets unchanged) until top and bottom margins
    match. A few fixed-point iterations converge.
    """
    direction = (0.5, 0.75, 0.75)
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
    function = FUNCTIONS[args.function]
    n = args.resolution
    domain = args.domain

    # Sample the function on an (n+1) x (n+1) lattice.
    grid = [
        [function(-domain + 2.0 * domain * i / n, -domain + 2.0 * domain * j / n) for i in range(n + 1)]
        for j in range(n + 1)
    ]
    flat = [value for row in grid for value in row]
    low, high = min(flat), max(flat)
    span = high - low if high > low else 1.0

    def height(value: float) -> float:
        return round((value - low) / span * args.fit, 5)

    def color(value: float) -> list[float]:
        return viridis((value - low) / span)

    def vertex(i: int, j: int) -> list[float]:
        x = round(-domain + 2.0 * domain * i / n, 5)
        z = round(-domain + 2.0 * domain * j / n, 5)
        return [x, height(grid[j][i]), z]

    objects = []
    for j in range(n):
        for i in range(n):
            a, b, c, d = vertex(i, j), vertex(i + 1, j), vertex(i + 1, j + 1), vertex(i, j + 1)
            # Triangle color from the average of the three corner samples.
            for tri in ((a, b, c, (grid[j][i], grid[j][i + 1], grid[j + 1][i + 1])),
                        (a, c, d, (grid[j][i], grid[j + 1][i + 1], grid[j + 1][i]))):
                objects.append({
                    "tipo": "triangulo",
                    "vertices": [tri[0], tri[1], tri[2]],
                    "color": color(sum(tri[3]) / 3.0),
                })

    if args.plane:
        objects.append({
            "tipo": "plano",
            "punto": [0.0, 0.0, 0.0],
            "normal": [0.0, 1.0, 0.0],
            "color": [0.5, 0.5, 0.5],
        })

    points = [vertex(i, j) for j in range(n + 1) for i in range(n + 1)]
    camera, center = camera_for(points, args.width, args.height, args.fov)

    scale = max(domain, args.fit)

    return {
        "imagen": {"ancho": args.width, "alto": args.height},
        "camara": {
            "posicion": list(camera),
            "mira_a": [round(c, 3) for c in center],
            "fov": args.fov,
        },
        "fondo": [0.02, 0.02, 0.05],
        "luz_ambiental": 0.2,
        "luces": [
            {"posicion": [round(1.4 * scale, 3), round(2.0 * scale, 3), round(1.6 * scale, 3)], "intensidad": 0.9},
            {"posicion": [round(-1.8 * scale, 3), round(1.0 * scale, 3), round(-1.2 * scale, 3)], "intensidad": 0.35},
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
            f"{args.output}: {args.function}, {args.resolution}x{args.resolution} lattice, "
            f"{len(scene['objetos'])} objects, {len(text)} bytes",
            file=sys.stderr,
        )
    else:
        print(text)

    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
