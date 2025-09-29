#![allow(dead_code)]

use std::sync::Arc;

use nalgebra::Vector3;

use crate::{
    camera::Camera,
    hittable_list::HittableList,
    material::{Dielectric, Lambertian, Metal},
    sphere::Sphere,
    utils::{random_double, random_double_range, random_vec3, random_vec3_in_range, vec3_mul},
};

mod camera;
mod color;
mod hittable;
mod hittable_list;
mod interval;
mod material;
mod ray;
mod sphere;
mod utils;

fn main() {
    env_logger::init();

    // World
    let mut world = HittableList::new();

    let material_ground = Arc::new(Lambertian::new(Vector3::new(0.5, 0.5, 0.5)));
    let sp_ground = Sphere::new(Vector3::new(0.0, -1000.0, 0.0), 1000.0, material_ground);
    world.add(&sp_ground);

    let mut world_objects = Vec::new();

    for a in -11..11 {
        for b in -11..11 {
            let choose_mat = random_double();
            let center = Vector3::new(
                a as f32 + 0.9 * random_double(),
                0.2,
                b as f32 + 0.9 * random_double(),
            );

            if (center - Vector3::new(4.0, 0.2, 0.0)).norm() > 0.9 {
                if choose_mat < 0.8 {
                    // diffuse
                    let albedo = vec3_mul(&random_vec3(), &random_vec3());
                    let sphere_material = Arc::new(Lambertian::new(albedo));
                    world_objects.push(Sphere::new(center, 0.2, sphere_material));
                } else if choose_mat < 0.95 {
                    // metal
                    let albedo = random_vec3_in_range(0.5, 1.0);
                    let fuzz = random_double_range(0.0, 0.5);
                    let sphere_material = Arc::new(Metal::new(albedo, fuzz));
                    world_objects.push(Sphere::new(center, 0.2, sphere_material));
                } else {
                    // glass
                    let sphere_material = Arc::new(Dielectric::new(1.5));
                    world_objects.push(Sphere::new(center, 0.2, sphere_material));
                }
            }
        }
    }

    let m1 = Arc::new(Dielectric::new(1.5));
    let s1 = Sphere::new(Vector3::new(0.0, 1.0, 0.0), 1.0, m1);
    world.add(&s1);

    let m2 = Arc::new(Lambertian::new(Vector3::new(0.4, 0.2, 0.1)));
    let s2 = Sphere::new(Vector3::new(-4.0, 1.0, 0.0), 1.0, m2);
    world.add(&s2);

    let m3 = Arc::new(Metal::new(Vector3::new(0.7, 0.6, 0.5), 0.0));
    let s3 = Sphere::new(Vector3::new(4.0, 1.0, 0.0), 1.0, m3);
    world.add(&s3);

    for obj in world_objects.iter() {
        world.add(obj);
    }

    let mut cam = Camera::new();
    cam.aspect_ratio = 16.0 / 9.0;
    cam.image_width = 1200;
    cam.samples_per_pixel = 500;
    cam.max_depth = 50;

    cam.vfov = 20.0;
    cam.look_from = Vector3::new(13.0, 2.0, 3.0);
    cam.look_at = Vector3::new(0.0, 0.0, 0.0);
    cam.vup = Vector3::new(0.0, 1.0, 0.0);

    cam.defocus_angle = 0.6;
    cam.focus_dst = 10.0;

    cam.render(&world);
}
