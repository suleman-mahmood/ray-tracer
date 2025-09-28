use std::f32;

use rand::Rng;

pub const INFINITY: f32 = f32::MAX;
pub const PI: f32 = f32::consts::PI;

#[inline]
pub fn degrees_to_radians(degrees: f32) -> f32 {
    degrees * PI / 180.0
}

#[inline]
pub fn random_double() -> f32 {
    random_double_range(0.0, 1.0)
}

#[inline]
pub fn random_double_range(min: f32, max: f32) -> f32 {
    let mut rng = rand::rng();
    rng.random_range(min..max)
}
