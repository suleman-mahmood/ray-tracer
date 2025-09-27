use std::{
    fs::File,
    io::{BufWriter, Write},
};

use nalgebra::Vector3;

pub fn write_color(writer: &mut BufWriter<File>, pixel_color: Vector3<f32>) -> anyhow::Result<()> {
    let r = (255.999 * pixel_color.x) as u16;
    let g = (255.999 * pixel_color.y) as u16;
    let b = (255.999 * pixel_color.z) as u16;

    writeln!(writer, "{} {} {}", r, g, b)?;

    Ok(())
}
