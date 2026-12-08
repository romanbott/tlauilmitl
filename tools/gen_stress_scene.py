#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.11"
# ///
"""Generate a stress-test scene for tlauilmitl.

A side x side x side lattice of small spheres, `--spacing` apart, each
colored by its lattice position (red along x, green along y, blue along z).
The camera is placed automatically so the whole lattice is in frame.

Usage:
    uv run tools/gen_stress_scene.py -o examples/stress_lattice.json
    uv run tools/gen_stress_scene.py --side 6 --spacing 0.5 --plane
"""

from __future__ import annotations

import argparse
import json
import math
import sys


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)

    parser.add_argument("--side", type=int, default=10, help="spheres per axis (default: 10)")
    parser.add_argument(
        "--spacing",
        type=float,
        default=0.5,
        help="distance between sphere centers (default: 0.5)",
    )
    parser.add_argument("--radius", type=float, default=0.1, help="sphere radius (default: 0.1)")
    parser.add_argument("--width", type=int, default=400, help="image width (default: 400)")
    parser.add_argument("--height", type=int, default=225, help="image height (default: 225)")
    parser.add_argument(
        "--fov",
        type=float,
        default=70.0,
        help="horizontal field of view in degrees (default: 70)",
    )
    parser.add_argument(
        "--plane",
        action="store_true",
        help="add a ground plane below the lattice",
    )
    parser.add_argument("-o", "--output", help="output file (default: stdout)")

    return parser.parse_args(argv)


def camera_for(
    side: int,
    spacing: float,
    radius: float,
    width: int,
    height: int,
    fov: float,
) -> tuple[float, float, float]:
    """Place the camera on a diagonal so the lattice's bounding sphere fits.

    The bounding sphere is what must be visible: its angular radius must fit
    inside the smaller of the two half-fields of view, with some margin.
    """
    half_span = (side - 1) * spacing / 2
    bounding = math.sqrt(3) * (half_span + radius)

    horizontal = math.radians(fov) / 2
    vertical = math.atan(math.tan(horizontal) * height / width)
    limit = min(horizontal, vertical) * 0.85

    distance = bounding / math.sin(limit)

    direction = (0.6, 0.45, 0.8)
    norm = math.sqrt(sum(component * component for component in direction))

    return tuple(round(component / norm * distance, 3) for component in direction)


def build_scene(args: argparse.Namespace) -> dict:
    side = args.side
    center = (side - 1) / 2

    objects = []
    for i in range(side):
        for j in range(side):
            for k in range(side):
                objects.append(
                    {
                        "tipo": "esfera",
                        "centro": [
                            round((i - center) * args.spacing, 4),
                            round((j - center) * args.spacing, 4),
                            round((k - center) * args.spacing, 4),
                        ],
                        "radio": args.radius,
                        "color": [
                            round(i / max(side - 1, 1), 4),
                            round(j / max(side - 1, 1), 4),
                            round(k / max(side - 1, 1), 4),
                        ],
                    }
                )

    if args.plane:
        half_span = (side - 1) * args.spacing / 2
        objects.append(
            {
                "tipo": "plano",
                "punto": [0.0, round(-(half_span + args.radius + 0.1), 4), 0.0],
                "normal": [0.0, 1.0, 0.0],
                "color": [0.55, 0.55, 0.55],
            }
        )

    return {
        "imagen": {"ancho": args.width, "alto": args.height},
        "camara": {
            "posicion": list(
                camera_for(side, args.spacing, args.radius, args.width, args.height, args.fov)
            ),
            "mira_a": [0.0, 0.0, 0.0],
            "fov": args.fov,
        },
        "fondo": [0.02, 0.02, 0.05],
        "luz_ambiental": 0.15,
        "luces": [
            {"posicion": [12.0, 10.0, 8.0], "intensidad": 0.9},
            {"posicion": [-10.0, 6.0, -8.0], "intensidad": 0.4},
        ],
        "objetos": objects,
    }


def main(argv: list[str]) -> int:
    args = parse_args(argv)
    scene = build_scene(args)
    text = json.dumps(scene, indent=2)

    if args.output:
        with open(args.output, "w", encoding="utf-8") as handle:
            handle.write(text + "\n")
        print(
            f"{args.output}: {len(scene['objetos'])} objects, {len(text)} bytes",
            file=sys.stderr,
        )
    else:
        print(text)

    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
