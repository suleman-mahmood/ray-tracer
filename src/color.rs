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

    let r = linear_to_gamma(pixel_color.x);
    let g = linear_to_gamma(pixel_color.y);
    let b = linear_to_gamma(pixel_color.z);

    let r = (256.0 * intensity.clamp(r)) as u16;
    let g = (256.0 * intensity.clamp(g)) as u16;
    let b = (256.0 * intensity.clamp(b)) as u16;

    writeln!(writer, "{} {} {}", r, g, b)?;

    Ok(())
}

#[inline]
pub fn linear_to_gamma(linear_component: f32) -> f32 {
    if linear_component > 0.0 {
        linear_component.sqrt()
    } else {
        0.0
    }
}
