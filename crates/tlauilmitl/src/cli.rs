use std::fs::File;

use tlauilmitl::ppm::write_p6;
use tlauilmitl::renderer::{ChunkedRenderer, Renderer, SequentialRenderer};
use tlauilmitl::scene::load_scene;

// TODO: add option for the queued vs chunked renderer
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
    let scene = load_scene(&options.scene_path).map_err(|error| error.to_string())?;

    let renderer: Box<dyn Renderer> = match options.workers {
        1 => Box::new(SequentialRenderer),
        workers => Box::new(ChunkedRenderer::new(workers)),
    };
    let framebuffer = renderer.render(&scene);

    let file = File::create(&options.output_path)
        .map_err(|error| format!("cannot write '{}': {error}", options.output_path))?;

    write_p6(file, &framebuffer).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::parse_options;

    fn owned(args: &[&str]) -> Vec<String> {
        args.iter().map(|arg| arg.to_string()).collect()
    }

    #[test]
    fn test_parse_options_accepts_flag_and_defaults_to_one() {
        let options = parse_options(&owned(&["a.json", "out.ppm"])).unwrap();
        assert_eq!(options.workers, 1);

        let options = parse_options(&owned(&["a.json", "out.ppm", "--trabajadores", "4"])).unwrap();
        assert_eq!(options.workers, 4);
    }

    #[test]
    fn test_parse_options_rejects_missing_and_invalid_input() {
        assert!(parse_options(&owned(&["only.json"])).is_err());
        assert!(parse_options(&owned(&["a.json", "b.ppm", "--trabajadores", "0"])).is_err());
        assert!(parse_options(&owned(&["a.json", "b.ppm", "--trabajadores", "x"])).is_err());
    }
}
