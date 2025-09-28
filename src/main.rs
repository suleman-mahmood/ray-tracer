#![allow(dead_code)]

use nalgebra::Vector3;

use crate::{camera::Camera, hittable_list::HittableList, sphere::Sphere};

mod camera;
mod color;
mod hittable;
mod hittable_list;
mod interval;
mod ray;
mod sphere;
mod utils;

fn main() {
    env_logger::init();

    // World
    let mut world = HittableList::new();

    let s1 = Sphere::new(Vector3::new(0.0, 0.0, -1.0), 0.5);
    world.add(&s1);

    let s2 = Sphere::new(Vector3::new(0.0, -100.5, -1.0), 100.0);
    world.add(&s2);

    let mut cam = Camera::new();
    cam.aspect_ratio = 16.0 / 9.0;
    cam.image_width = 400;
    cam.samples_per_pixel = 100;
    cam.max_depth = 50;

    cam.render(&world);
}
