#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.11"
# ///
"""Convert a Wavefront OBJ mesh into a tlauilmitl scene of triangles.

Usage:
    uv run tools/gen_mesh_scene.py --obj assets/teapot.obj -o examples/teapot.json --plane
"""

from __future__ import annotations

import argparse
import json
import math
import sys


def parse_args(argv):
    parser = argparse.ArgumentParser(description=__doc__)

    parser.add_argument("--obj", required=True, help="input Wavefront OBJ file")
    parser.add_argument("-o", "--output", help="output file (default: stdout)")
    parser.add_argument("--width", type=int, default=400)
    parser.add_argument("--height", type=int, default=225)
    parser.add_argument("--fov", type=float, default=60.0, help="horizontal fov in degrees")
    parser.add_argument(
        "--fit", type=float, default=3.0, help="rescale the mesh to this height"
    )
    parser.add_argument(
        "--color", default="0.85,0.80,0.72", help="r,g,b applied to every triangle"
    )
    parser.add_argument(
        "--plane", action="store_true", help="ground plane under the mesh"
    )

    return parser.parse_args(argv)


def load_obj(path):
    vertices, faces = [], []

    with open(path, encoding="utf-8") as handle:
        for line in handle:
            parts = line.split()
            if not parts:
                continue

            if parts[0] == "v":
                vertices.append(tuple(float(p) for p in parts[1:4]))
            elif parts[0] == "f":
                # 'f 1 2 3', 'f 1/1 2/2', 'f 1//1'; negative indices are relative.
                face = []
                for token in parts[1:]:
                    index = int(token.split("/")[0])
                    face.append(index - 1 if index > 0 else len(vertices) + index)
                faces.append(face)

    return vertices, faces


def normalize(vertices, fit):
    """Center on x/z, sit the bottom at y=0, scale so the height is `fit`."""
    xs = [v[0] for v in vertices]
    ys = [v[1] for v in vertices]
    zs = [v[2] for v in vertices]

    center_x = (min(xs) + max(xs)) / 2
    min_y = min(ys)
    center_z = (min(zs) + max(zs)) / 2
    scale = fit / (max(ys) - min(ys))

    return [
        (
            round((x - center_x) * scale, 5),
            round((y - min_y) * scale, 5),
            round((z - center_z) * scale, 5),
        )
        for (x, y, z) in vertices
    ]


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def cross(a, b):
    return (
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    )


def build_scene(args):
    vertices, faces = load_obj(args.obj)
    vertices = normalize(vertices, args.fit)

    color = [float(c) for c in args.color.split(",")]

    # Degenerate triangles (zero area after rounding) must be skipped: the
    # scene decoder rejects collinear vertices by design.
    objects = []
    skipped = 0
    for face in faces:
        for n in range(1, len(face) - 1):
            a, b, c = vertices[face[0]], vertices[face[n]], vertices[face[n + 1]]
            normal = cross(sub(b, a), sub(c, a))
            if normal == (0.0, 0.0, 0.0):
                skipped += 1
                continue

            objects.append(
                {
                    "tipo": "triangulo",
                    "vertices": [list(a), list(b), list(c)],
                    "color": color,
                }
            )

    if args.plane:
        objects.append(
            {
                "tipo": "plano",
                "punto": [0.0, 0.0, 0.0],
                "normal": [0.0, 1.0, 0.0],
                "color": [0.55, 0.55, 0.55],
            }
        )

    # Auto-frame: camera on a diagonal so the bounding sphere fits in view.
    xs = [v[0] for v in vertices]
    ys = [v[1] for v in vertices]
    zs = [v[2] for v in vertices]

    center = (
        (min(xs) + max(xs)) / 2,
        (min(ys) + max(ys)) / 2,
        (min(zs) + max(zs)) / 2,
    )
    half_diagonal = math.sqrt(
        ((max(xs) - min(xs)) / 2) ** 2
        + ((max(ys) - min(ys)) / 2) ** 2
        + ((max(zs) - min(zs)) / 2) ** 2
    )

    horizontal = math.radians(args.fov) / 2
    vertical = math.atan(math.tan(horizontal) * args.height / args.width)
    distance = half_diagonal / math.sin(min(horizontal, vertical) * 0.85)

    direction = (0.6, 0.45, 0.8)
    norm = math.sqrt(sum(component * component for component in direction))
    camera = tuple(
        round(component + offset / norm * distance, 3)
        for component, offset in zip(center, direction)
    )
    look_at = tuple(round(component, 3) for component in center)

    scene = {
        "imagen": {"ancho": args.width, "alto": args.height},
        "camara": {"posicion": list(camera), "mira_a": list(look_at), "fov": args.fov},
        "fondo": [0.02, 0.02, 0.05],
        "luz_ambiental": 0.15,
        "luces": [
            {
                "posicion": [round(3 * args.fit, 3), round(4 * args.fit, 3), round(4 * args.fit, 3)],
                "intensidad": 0.9,
            },
            {
                "posicion": [round(-4 * args.fit, 3), round(2 * args.fit, 3), round(-3 * args.fit, 3)],
                "intensidad": 0.35,
            },
        ],
        "objetos": objects,
    }

    return scene, skipped


def main(argv):
    args = parse_args(argv)
    scene, skipped = build_scene(args)
    text = json.dumps(scene, indent=2)

    if args.output:
        with open(args.output, "w", encoding="utf-8") as handle:
            handle.write(text + "\n")
        print(
            f"{args.output}: {len(scene['objetos'])} objects "
            f"({skipped} degenerate skipped), {len(text)} bytes",
            file=sys.stderr,
        )
    else:
        print(text)

    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
