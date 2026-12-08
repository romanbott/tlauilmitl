# Tlauilmitl

A toy raytracer written in Rust. The name combines `tlauilli` ("light") with `mitl` ("arrow"),
meaning "ray of light".

Final project for _Modelado y Programación_ (Facultad de Ciencias, UNAM).

## Overview

`tlauilmitl` reads a scene description from a JSON file, renders it, and writes
a binary PPM (P6) image. The renderer supports:

- **Objects**: spheres, planes and triangles, enough for arbitrary triangle
  meshes.
- **Lighting**: ambient light plus Lambert diffuse from any number of point
  lights, with shadow rays.
- **Output**: binary PPM (P6), one ray per pixel.
- **Parallel rendering**: `--trabajadores N` splits the image across N threads
  with two interchangeable strategies, static row chunks (`bloques`) and a
  self-balancing row queue (`cola`). Both write directly into disjoint `&mut`
  slices of the framebuffer. The borrow checker proves the disjointness, so the
  image itself needs no lock.

The scene decoder (`crates/tlauilmitl/src/decode`) validates every field and
reports path-aware errors (`$.objetos[3].radio: must be greater than 0`). The
CLI turns every failure into a single clear message and a non-zero exit.

## Dependencies

The only dependency is **`tlajtol-json`**, the JSON parser built on the team's
own lexer/parser toolkit
[`tlajtol`](https://github.com/romanbott/tlajtolkwawitl), pinned at git tag
`v0.1.1`. It provides the generic `JsonValue` DOM. Everything above it is
implemented in this repository: the typed decoding layer, the validation and
the scene types. There are no third-party crates.

## How to run

Build in release mode. The difference is dramatic, because this is a CPU-bound
renderer.

```sh
cargo build --release
```

Render a scene:

```sh
./target/release/tlauilmitl <escena.json> <salida.ppm> \
    [--trabajadores N] [--estrategia bloques|cola]
```

- `--trabajadores N`: worker count. The default is 1, and 1 always renders
  sequentially.
- `--estrategia`: parallel strategy for N greater than 1. `bloques` uses static
  chunks and is the default. `cola` uses a work queue.

```sh
# the spec's sample scene, four workers
./target/release/tlauilmitl examples/spec_scene.json salida.ppm --trabajadores 4

# a 1000-sphere stress scene, work-queue strategy
./target/release/tlauilmitl examples/stress_lattice.json salida.ppm --trabajadores 16 --estrategia cola
```

Run the test suite:

```sh
cargo test
```

`examples/` contains the scene files together with their rendered images.

### Scene generators

The more elaborate scenes are generated procedurally by small `uv` scripts
(Python, standard library only) in `tools/`:

| Script                 | Produces                                                             |
| ---------------------- | -------------------------------------------------------------------- |
| `gen_stress_scene.py`  | lattice of colored spheres (stress test)                             |
| `gen_mesh_scene.py`    | a triangle scene from any Wavefront OBJ mesh                         |
| `gen_surface_scene.py` | plots of functions of two real parameters as a mesh, viridis-colored |
| `gen_torus_scene.py`   | a parametric torus                                                   |
| `bench.py`             | performance harness (times scenes across workers, plots results)     |

## Performance

### Renders

The reference scenes first. The left image is the specification's own sample
scene, rendered as is. The right one is the heaviest sphere benchmark, 1000
spheres on a ground plane.

<table>
<tr>
<td><img src="docs/render-spec.png" alt="spec sample scene"></td>
<td><img src="docs/render-stress.png" alt="stress scene"></td>
</tr>
<tr>
<td align="center">The specification's sample scene, rendered unchanged</td>
<td align="center">Benchmark scene: 1000 spheres on a ground plane</td>
</tr>
</table>

The extras. All three are triangle meshes loaded from JSON scenes. They
exercise the same intersection code as the spheres and planes, at a scale where
parallelism matters. The teapot data is the classic Utah teapot, in the public
domain, see Credits.

<table>
<tr>
<td><img src="docs/render-teapot.png" alt="Utah teapot"></td>
<td><img src="docs/render-torus.png" alt="viridis torus"></td>
<td><img src="docs/render-plot.png" alt="surface plot"></td>
</tr>
<tr>
<td align="center">Utah teapot: 15,704 triangles, lit and self-shadowing</td>
<td align="center">Torus: 13,824 triangles, colored by height through viridis</td>
<td align="center">Ripple surface: 18,432 triangles, colored by f(x,y) through viridis</td>
</tr>
</table>

### Methodology

`tools/bench.py` builds the binary in release mode and runs each scene once per
(worker count, strategy) combination. It times wall-clock execution including
scene parsing and the PPM write, and records CPU time as well. The required
table below uses the average of 3 runs on a 400 × 225 scene. The 1080p rows are
single runs on a heavier scene, because the machine is shared and those take
minutes. The harness and the raw measurements live in `bench/` (`raw.tsv`,
`summary.tsv`).

### Tables

**Required table**: `examples/stress_lattice.json`, 1000 spheres, 400 × 225, average of
3 runs.

| Workers | bloques (s) | speedup | cola (s) | speedup |
| ------: | ----------: | ------: | -------: | ------: |
|       1 |       0.674 |   1.00× |    0.673 |   1.00× |
|       2 |       0.368 |   1.83× |    0.357 |   1.88× |
|       4 |       0.235 |   2.86× |    0.210 |   3.21× |
|       8 |       0.180 |   3.74× |    0.138 |   4.86× |

The work queue's advantage becomes more apparent as the worker count increases.
Row costs vary a lot, some rows cross a thousand spheres and others are empty background,
so a static split leaves idling workers, while the queue keeps all workers busy
until the very last rows.

**1080p extras**: sphere and triangle scenes, 1 vs 16 workers.

| Scene                                   |    T(1) | T(16) bloques |     T(16) cola | speedup (cola) |
| --------------------------------------- | ------: | ------------: | -------------: | -------------: |
| `stress_lattice_1080p` (1000 spheres)   | 14.83 s | 1.87 s (7.9×) |  1.50 s (9.9×) |      **9.94×** |
| `stress2` (1000 spheres + ground plane) | 36.52 s | 4.59 s (8.0×) | 3.60 s (10.2×) |     **10.16×** |
| `torus_1080p` (13,824 triangles)        | 511.9 s |           n/a |         55.9 s |      **9.15×** |

### Graphs

<table>
<tr>
<td><img src="bench/plot_speedup.png" alt="speedup vs workers, all scenes"></td>
</tr>
<tr>
<td align="center">Speedup vs worker count, all benchmarked scenes (solid = bloques, dashed = cola).</td>
</tr>
<tr>
<td><img src="bench/plot_1080p_speedup.png" alt="speedup vs workers, 1080p scenes"></td>
</tr>
<tr>
<td align="center">Same, restricted to 1080p scenes, including the heavy torus.</td>
</tr>
</table>

### Why the speedup is not equal to the worker count

Two effects are visible in the data, and both follow the shape of Amdahl's law.

- **Fixed serial work.** Parsing the scene, spawning threads and writing the
  PPM are not parallelized. On the 400 × 225 scene the total work is about
  0.7 s, so they are a visible fraction, and the fitted parallel fraction is
  about _p ≈ 0.91_. On the 1080p scene the same overhead is amortized over
  about 15 s, and _p ≈ 0.96_. This is why the heavier run gets closer to linear
  speedup even though the code is identical.
- **Hardware limits.** The 16 workers are logical processors. CPU-time divided
  by wall-time reaches about 15 during the heavy runs, while the wall-clock
  speedup saturates near 9 to 10×. Two things can cause that gap. SMT lets two
  logical processors share one physical core. Hybrid designs mix performance
  and efficiency cores, and the slowest worker sets the pace. The benchmark
  therefore reports wall time, which is the metric a user experiences.
- **Tiny scenes.** The specification's sample scene renders in about 20 ms, and
  its measured speedup stays near 1.8× at 8 workers, because the fixed costs
  are essentially the whole render. That is why the required table uses the
  1000-sphere scene at the same resolution.

### What other hardware would tell

This machine cannot separate the two hardware explanations above. The same
harness on different hardware could.

- On a CPU with N physical cores and no SMT, the wall speedup should approach
  N, and CPU-time divided by wall-time should also sit close to N.
- On an SMT machine, CPU-time divided by wall-time exceeds the wall speedup,
  because each physical core serves two logical processors.
- On a hybrid P/E machine, the wall speedup should stay below the worker count,
  and the gap should grow with more workers, since the render is limited by the
  slowest core type. Run-to-run variance should also be higher, because the
  scheduler places threads differently on each run.

`tools/bench.py` already records both times, so no code changes are needed. Run
`uv run tools/bench.py run ... -o other.tsv` on another machine and plot it to
fill the comparison.

## Credits

- Utah teapot: Martin Newell, University of Utah, 1975. Model data in the
  public domain, distributed as CC0 via
  [casual-effects.com](https://casual-effects.com/data).
- The viridis colormap anchors embedded in the scene generators come from
  matplotlib's published color tables.

## License

MIT
