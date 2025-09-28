use std::{
    fs::File,
    io::{BufWriter, Write},
};

use nalgebra::Vector3;

use crate::interval::Interval;

pub fn write_color(writer: &mut BufWriter<File>, pixel_color: Vector3<f32>) -> anyhow::Result<()> {
    let intensity = Interval {
        min: 0.000,
        max: 0.999,
    };

    let r = (256.0 * intensity.clamp(pixel_color.x)) as u16;
    let g = (256.0 * intensity.clamp(pixel_color.y)) as u16;
    let b = (256.0 * intensity.clamp(pixel_color.z)) as u16;

    writeln!(writer, "{} {} {}", r, g, b)?;

    Ok(())
}
