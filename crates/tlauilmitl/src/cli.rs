use std::fs::File;

use tlauilmitl::ppm::write_p6;
use tlauilmitl::renderer::render;
use tlauilmitl::scene::load_scene;

pub struct Options {
    pub scene_path: String,
    pub output_path: String,
    pub workers: usize,
}

pub fn parse_options(args: &[String]) -> Result<Options, String> {
    let mut positional: Vec<&String> = Vec::new();
    let mut workers: Option<usize> = None;

    let mut args = args.iter();
    while let Some(arg) = args.next() {
        if arg == "--trabajadores" {
            let Some(value) = args.next() else {
                return Err("--trabajadores requires a number".to_string());
            };

            let count: usize = value
                .parse()
                .map_err(|_| format!("invalid worker count: {value}"))?;

            if count == 0 {
                return Err("worker count must be at least 1".to_string());
            }

            workers = Some(count);
        } else {
            positional.push(arg);
        }
    }

    if positional.len() != 2 {
        return Err("usage: tlauilmitl <escena.json> <salida.ppm> [--trabajadores N]".to_string());
    }

    Ok(Options {
        scene_path: positional[0].clone(),
        output_path: positional[1].clone(),
        workers: workers.unwrap_or(1),
    })
}

pub fn run(options: &Options) -> Result<(), String> {
    // Single-threaded for now
    let scene = load_scene(&options.scene_path).map_err(|error| error.to_string())?;
    let framebuffer = render(&scene);

    let file = File::create(&options.output_path)
        .map_err(|error| format!("cannot write '{}': {error}", options.output_path))?;

    write_p6(file, &framebuffer).map_err(|error| error.to_string())
}
