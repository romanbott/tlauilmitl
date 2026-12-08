#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.11"
# dependencies = ["matplotlib"]
# ///
"""Benchmark tlauilmitl and plot the results.

Usage:
    uv run tools/bench.py run --runs 3 --workers 1,2,4,8 --strategies bloques,cola \
        -o bench/raw.tsv examples/triangle.json examples/stress_lattice.json
    uv run tools/bench.py run --append --runs 1 -o bench/raw.tsv examples/teapot.json
    uv run tools/bench.py plot --tsv bench/raw.tsv -o bench/bench.png
"""

from __future__ import annotations

import argparse
import csv
import resource
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BINARY = ROOT / "target" / "release" / "tlauilmitl"


def parse_args(argv):
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)

    run = sub.add_parser("run", help="time the renderer over scenes/workers/runs")
    run.add_argument("scenes", nargs="+", help="scene JSON files")
    run.add_argument("--runs", type=int, default=3)
    run.add_argument("--workers", default="1,2,4,8")
    run.add_argument("--strategies", default="bloques,cola")
    run.add_argument("-o", "--output", required=True, help="raw TSV path")
    run.add_argument("--append", action="store_true", help="append to an existing TSV")

    plot = sub.add_parser("plot", help="aggregate a raw TSV and draw the charts")
    plot.add_argument("--tsv", required=True)
    plot.add_argument("-o", "--output", required=True, help="PNG path stem")
    plot.add_argument("--summary", help="summary TSV path (default: next to the PNG)")
    plot.add_argument(
        "--scenes", help="comma-separated scene names to keep (default: all)"
    )

    return parser.parse_args(argv)


def cmd_run(args):
    subprocess.run(["cargo", "build", "--release"], check=True, cwd=ROOT)

    workers = [int(w) for w in args.workers.split(",")]
    strategies = [s.strip() for s in args.strategies.split(",") if s.strip()]

    out = Path(args.output)
    out.parent.mkdir(parents=True, exist_ok=True)
    write_header = not (args.append and out.exists())

    handle = open(out, "a" if args.append else "w", newline="")
    writer = csv.writer(handle, delimiter="\t")
    if write_header:
        writer.writerow(["scene", "strategy", "workers", "run", "wall_s", "user_s"])

    render_out = tempfile.mkstemp(suffix=".ppm")[1]

    total = len(args.scenes) * len(strategies) * len(workers) * args.runs
    done = 0

    for scene in args.scenes:
        for strategy in strategies:
            for count in workers:
                for run in range(1, args.runs + 1):
                    before = resource.getrusage(resource.RUSAGE_CHILDREN)
                    start = time.perf_counter()

                    subprocess.run(
                        [str(BINARY), scene, render_out,
                         "--trabajadores", str(count), "--estrategia", strategy],
                        check=True,
                        cwd=ROOT,
                    )

                    wall = time.perf_counter() - start
                    after = resource.getrusage(resource.RUSAGE_CHILDREN)
                    user = (after.ru_utime - before.ru_utime) + (
                        after.ru_stime - before.ru_stime
                    )

                    writer.writerow(
                        [Path(scene).stem, strategy, count, run, f"{wall:.4f}", f"{user:.4f}"]
                    )
                    handle.flush()

                    done += 1
                    print(
                        f"[{done}/{total}] {Path(scene).name} {strategy} "
                        f"w={count} run={run} -> {wall:.3f}s (cpu {user:.3f}s)",
                        file=sys.stderr,
                    )

    handle.close()
    Path(render_out).unlink(missing_ok=True)
    print(f"wrote {out}", file=sys.stderr)


def cmd_plot(args):
    import matplotlib

    matplotlib.use("Agg")
    import matplotlib.pyplot as plt

    rows = []
    with open(args.tsv, newline="") as handle:
        for row in csv.DictReader(handle, delimiter="\t"):
            rows.append(
                {
                    "scene": row["scene"],
                    "strategy": row["strategy"],
                    "workers": int(row["workers"]),
                    "wall_s": float(row["wall_s"]),
                    "user_s": float(row["user_s"]),
                }
            )

    groups = {}
    order = []
    for row in rows:
        key = (row["scene"], row["strategy"], row["workers"])
        if key not in groups:
            groups[key] = []
            order.append(key)
        groups[key].append(row)

    summaries = {}
    for key, samples in groups.items():
        summaries[key] = {
            "runs": len(samples),
            "mean_wall": statistics.mean(s["wall_s"] for s in samples),
            "std_wall": statistics.stdev([s["wall_s"] for s in samples]) if len(samples) > 1 else 0.0,
            "mean_user": statistics.mean(s["user_s"] for s in samples),
        }

    def speedup(scene, strategy, workers):
        baseline = summaries.get((scene, strategy, 1))
        if baseline is None or baseline["mean_wall"] == 0:
            return None
        return baseline["mean_wall"] / summaries[(scene, strategy, workers)]["mean_wall"]

    # Summary TSV.
    summary_path = Path(args.summary or Path(args.output).with_name("summary.tsv"))
    summary_path.parent.mkdir(parents=True, exist_ok=True)
    with open(summary_path, "w", newline="") as handle:
        writer = csv.writer(handle, delimiter="\t")
        writer.writerow(
            ["scene", "strategy", "workers", "runs", "mean_wall_s", "std_wall_s",
             "mean_user_s", "speedup_vs_1"]
        )
        for key in order:
            scene, strategy, workers = key
            s = summaries[key]
            sp = speedup(scene, strategy, workers)
            writer.writerow(
                [scene, strategy, workers, s["runs"], f"{s['mean_wall']:.4f}",
                 f"{s['std_wall']:.4f}", f"{s['mean_user']:.4f}",
                 "" if sp is None else f"{sp:.3f}"]
            )

    if args.scenes:
        keep = {name.strip() for name in args.scenes.split(",") if name.strip()}
        order = [key for key in order if key[0] in keep]
        summaries = {key: value for key, value in summaries.items() if key[0] in keep}

    scenes = list(dict.fromkeys(key[0] for key in order))
    strategies = list(dict.fromkeys(key[1] for key in order))
    styles = {name: style for name, style in zip(strategies, ["-", "--", ":", "-."])}
    palette = plt.cm.tab20.colors

    figure_wall, wall = plt.subplots(figsize=(11, 6))
    figure_speedup, speedup_plot = plt.subplots(figsize=(11, 6))

    for index, scene in enumerate(scenes):
        color = palette[index % len(palette)]
        # stress_lattice / stress_lattice_1080p are the spec's required scene: draw them thick
        # and last so they read clearly through the crowd.
        is_featured = scene.startswith("stress_lattice")
        linewidth = 2.4 if is_featured else 1.2
        zorder = 10 if is_featured else 2

        for strategy in strategies:
            points = sorted(
                (key[2], summaries[key])
                for key in order
                if key[0] == scene and key[1] == strategy
            )
            if not points:
                continue
            xs = [w for w, _ in points]
            ys = [s["mean_wall"] for _, s in points]
            errs = [s["std_wall"] for _, s in points]

            wall.errorbar(
                xs, ys, yerr=errs, capsize=2, marker="o", markersize=4,
                linestyle=styles[strategy], color=color,
                linewidth=linewidth, zorder=zorder,
            )

            xs_sp = [w for w, _ in points if speedup(scene, strategy, w) is not None]
            ys_sp = [speedup(scene, strategy, w) for w in xs_sp]
            if len(xs_sp) >= 2:
                speedup_plot.plot(
                    xs_sp, ys_sp, marker="o", markersize=4,
                    linestyle=styles[strategy], color=color,
                    linewidth=linewidth, zorder=zorder,
                )

    all_workers = sorted({key[2] for key in order})
    speedup_plot.plot(
        all_workers, all_workers, linestyle=":", color="gray", label="ideal S = n"
    )

    handles = [
        plt.Line2D([], [], color=palette[i % len(palette)], linewidth=2)
        for i in range(len(scenes))
    ]
    strategy_handles = [
        plt.Line2D([], [], color="black", linewidth=1.6, linestyle=styles[name])
        for name in strategies
    ]
    legend_handles = handles + strategy_handles
    legend_labels = scenes + [f"strategy: {name}" for name in strategies]

    for axis in (wall, speedup_plot):
        axis.set_xlabel("workers")
        axis.set_xticks(all_workers)
        axis.grid(True, which="both", alpha=0.3)

    wall.legend(
        legend_handles,
        legend_labels,
        fontsize=7,
        loc="best",
        ncol=2 if len(scenes) > 6 else 1,
    )
    speedup_plot.legend(
        legend_handles + [plt.Line2D([], [], linestyle=":", color="gray")],
        legend_labels + ["ideal S = n"],
        fontsize=7,
        loc="best",
        ncol=2 if len(scenes) > 6 else 1,
    )

    wall.set_ylabel("wall time (s)")
    wall.set_title("wall time vs workers")
    wall.set_yscale("log")

    speedup_plot.set_ylabel("speedup  T(1)/T(n)")
    speedup_plot.set_title("speedup vs workers")

    stem = Path(args.output).with_suffix("")
    stem.parent.mkdir(parents=True, exist_ok=True)

    figure_wall.tight_layout()
    figure_wall.savefig(f"{stem}_wall.png", dpi=150)
    figure_speedup.tight_layout()
    figure_speedup.savefig(f"{stem}_speedup.png", dpi=150)
    print(f"wrote {stem}_wall.png, {stem}_speedup.png and {summary_path}", file=sys.stderr)


def main(argv):
    args = parse_args(argv)
    if args.command == "run":
        cmd_run(args)
    else:
        cmd_plot(args)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
