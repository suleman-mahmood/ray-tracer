#![allow(dead_code)]

use std::{
    fs::File,
    io::{BufWriter, Write},
};

use nalgebra::Vector3;

use crate::{hittable_list::HittableList, interval::Interval, sphere::Sphere};

mod color;
mod hittable;
mod hittable_list;
mod interval;
mod ray;
mod sphere;
mod utils;

fn main() {
    env_logger::init();

    // Image
    let aspect_ratio = 16.0 / 9.0;
    let image_width: u32 = 400;
    let image_height = {
        let h = image_width as f32 / aspect_ratio;
        let h = h as u32;
        if h < 1 { 1 } else { h }
    };

    // World
    let mut world = HittableList::new();

    let s1 = Sphere::new(Vector3::new(0.0, 0.0, -1.0), 0.5);
    world.add(&s1);

    let s2 = Sphere::new(Vector3::new(0.0, -100.5, -1.0), 100.0);
    world.add(&s2);

    // Camera
    let focal_length = 1.0;
    let viewport_height = 2.0;
    let viewport_width = viewport_height * (image_width as f32 / image_height as f32);
    let camera_center = Vector3::new(0.0 as f32, 0.0, 0.0);

    let viewport_u = Vector3::new(viewport_width, 0.0, 0.0);
    let viewport_v = Vector3::new(0.0, -viewport_height, 0.0);

    let pixel_delta_u = viewport_u / image_width as f32;
    let pixel_delta_v = viewport_v / image_height as f32;

    let viewport_upper_left =
        camera_center - Vector3::new(0.0, 0.0, focal_length) - viewport_u / 2.0 - viewport_v / 2.0;
    let pixel_00_loc = viewport_upper_left + 0.5 * (pixel_delta_u + pixel_delta_v);

    // Render

    let file = File::create("image.ppm").unwrap();
    let mut writer = BufWriter::new(file);

    writeln!(&mut writer, "P3").unwrap();
    writeln!(&mut writer, "{} {}", image_width, image_height).unwrap();
    writeln!(&mut writer, "255").unwrap();

    for j in 0..image_height {
        log::info!("Scanlines remaining: {}", image_height - j);

        for i in 0..image_width {
            let pixel_center =
                pixel_00_loc + (i as f32 * pixel_delta_u) + (j as f32 * pixel_delta_v);
            let ray_direction = pixel_center - camera_center;
            let r = ray::Ray::new(camera_center, ray_direction);

            let pixel_color = ray_color(r, &world);
            color::write_color(&mut writer, pixel_color).unwrap();
        }
    }

    log::info!("Done");
}

fn ray_color(r: ray::Ray, world: &dyn hittable::Hittable) -> Vector3<f32> {
    let mut rec = hittable::HitRecord::new();
    let interval = Interval {
        min: 0.0,
        max: utils::INFINITY,
    };

    if world.hit(&r, interval, &mut rec) {
        return 0.5 * (rec.normal + Vector3::new(1.0, 1.0, 1.0));
    }

    // Background color
    let unit_direction = r.direction().normalize();
    let a = 0.5 * (unit_direction.y + 1.0);
    (1.0 - a) * Vector3::new(1.0, 1.0, 1.0) + a * Vector3::new(0.5, 0.7, 1.0)
}
