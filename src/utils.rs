use std::f32;

use nalgebra::Vector3;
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

#[inline]
pub fn random_vec3() -> Vector3<f32> {
    Vector3::new(random_double(), random_double(), random_double())
}

#[inline]
pub fn random_vec3_in_range(min: f32, max: f32) -> Vector3<f32> {
    Vector3::new(
        random_double_range(min, max),
        random_double_range(min, max),
        random_double_range(min, max),
    )
}

#[inline]
pub fn random_unit_vector() -> Vector3<f32> {
    loop {
        let p = random_vec3_in_range(-1.0, 1.0);
        let lensq = p.norm_squared();
        if lensq <= 1.0 && lensq >= f32::MIN_POSITIVE {
            return p / lensq.sqrt();
        }
    }
}

#[inline]
pub fn random_unit_vector_on_hemisphere(normal: &Vector3<f32>) -> Vector3<f32> {
    let on_unit_sphere = random_unit_vector();
    if on_unit_sphere.dot(&normal) > 0.0 {
        on_unit_sphere
    } else {
        -on_unit_sphere
    }
}

#[inline]
pub fn near_zero(v: &Vector3<f32>) -> bool {
    let s = 1e-8;
    v.x.abs() < s && v.y.abs() < s && v.z.abs() < s
}

#[inline]
pub fn reflect(v: &Vector3<f32>, n: &Vector3<f32>) -> Vector3<f32> {
    v - 2.0 * v.dot(&n) * n
}

#[inline]
pub fn vec3_mul(u: &Vector3<f32>, v: &Vector3<f32>) -> Vector3<f32> {
    Vector3::new(u.x * v.x, u.y * v.y, u.z * v.z)
}

#[inline]
pub fn refract(uv: &Vector3<f32>, n: &Vector3<f32>, etai_over_etat: f32) -> Vector3<f32> {
    let cos_theta = (-uv).dot(&n).min(1.0);
    let r_out_perp = etai_over_etat * (uv + cos_theta * n);
    let r_out_parallel = -((1.0 - r_out_perp.norm_squared()).abs().sqrt()) * n;
    r_out_perp + r_out_parallel
}

#[inline]
pub fn random_in_unit_disk() -> Vector3<f32> {
    loop {
        let p = Vector3::new(
            random_double_range(-1.0, 1.0),
            random_double_range(-1.0, 1.0),
            0.0,
        );
        if p.norm_squared() < 1.0 {
            return p;
        }
    }
}
