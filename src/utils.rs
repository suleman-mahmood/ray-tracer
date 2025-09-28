use std::f32;

pub const INFINITY: f32 = f32::MAX;
pub const PI: f32 = f32::consts::PI;

#[inline]
pub fn degrees_to_radians(degrees: f32) -> f32 {
    degrees * PI / 180.0
}
