use std::io::{self, Write};

use crate::image::Framebuffer;

pub fn write_p6<W: Write>(mut out: W, framebuffer: &Framebuffer) -> io::Result<()> {
    writeln!(out, "P6")?;
    writeln!(out, "{} {}", framebuffer.width, framebuffer.height)?;
    writeln!(out, "255")?;

    let mut bytes = Vec::with_capacity(framebuffer.width * framebuffer.height * 3);
    for color in &framebuffer.pixels {
        bytes.extend_from_slice(&[to_byte(color.r), to_byte(color.g), to_byte(color.b)]);
    }

    out.write_all(&bytes)
}

fn to_byte(component: f64) -> u8 {
    ((component * 255.0).round()).clamp(0.0, 255.0) as u8
}
