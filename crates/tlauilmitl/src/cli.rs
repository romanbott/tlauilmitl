use std::fs::File;

use tlauilmitl::ppm::write_p6;
use tlauilmitl::renderer::{ChunkedRenderer, QueuedRenderer, Renderer, SequentialRenderer};
use tlauilmitl::scene::load_scene;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strategy {
    Bloques,
    Cola,
}

pub struct Options {
    pub scene_path: String,
    pub output_path: String,
    pub workers: usize,
    pub strategy: Strategy,
}

pub fn parse_options(args: &[String]) -> Result<Options, String> {
    let mut positional: Vec<&String> = Vec::new();
    let mut workers: Option<usize> = None;
    let mut strategy: Option<Strategy> = None;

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
        } else if arg == "--estrategia" {
            let Some(value) = args.next() else {
                return Err("--estrategia requires a name (bloques or cola)".to_string());
            };

            strategy = Some(match value.as_str() {
                "bloques" => Strategy::Bloques,
                "cola" => Strategy::Cola,
                other => return Err(format!("unknown strategy: {other} (bloques or cola)")),
            });
        } else {
            positional.push(arg);
        }
    }

    if positional.len() != 2 {
        return Err("usage: tlauilmitl <escena.json> <salida.ppm> [--trabajadores N] [--estrategia bloques|cola]".to_string());
    }

    Ok(Options {
        scene_path: positional[0].clone(),
        output_path: positional[1].clone(),
        workers: workers.unwrap_or(1),
        strategy: strategy.unwrap_or(Strategy::Bloques),
    })
}

pub fn run(options: &Options) -> Result<(), String> {
    let scene = load_scene(&options.scene_path).map_err(|error| error.to_string())?;

    let renderer: Box<dyn Renderer> = match options.workers {
        1 => Box::new(SequentialRenderer),
        workers => match options.strategy {
            Strategy::Bloques => Box::new(ChunkedRenderer::new(workers)),
            Strategy::Cola => Box::new(QueuedRenderer::new(workers)),
        },
    };

    let framebuffer = renderer.render(&scene);

    let file = File::create(&options.output_path)
        .map_err(|error| format!("cannot write '{}': {error}", options.output_path))?;

    write_p6(file, &framebuffer).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use crate::cli::Strategy;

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

    #[test]
    fn test_parse_options_defaults_to_chunked_strategy() {
        let options = parse_options(&owned(&["a.json", "out.ppm"])).unwrap();

        assert_eq!(options.workers, 1);
        assert_eq!(options.strategy, Strategy::Bloques);
    }

    #[test]
    fn test_parse_options_accepts_strategy_with_workers() {
        let options = parse_options(&owned(&[
            "a.json",
            "out.ppm",
            "--trabajadores",
            "8",
            "--estrategia",
            "cola",
        ]))
        .unwrap();

        assert_eq!(options.workers, 8);
        assert_eq!(options.strategy, Strategy::Cola);
    }

    #[test]
    fn test_parse_options_rejects_bad_strategy() {
        assert!(parse_options(&owned(&["a.json", "b.ppm", "--estrategia"])).is_err());
        assert!(parse_options(&owned(&["a.json", "b.ppm", "--estrategia", "stealing"])).is_err());
    }
}
