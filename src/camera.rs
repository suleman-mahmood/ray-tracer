use std::{
    fs::File,
    io::{BufWriter, Write},
};

use nalgebra::Vector3;

use crate::{
    color::write_color,
    hittable::{HitRecord, Hittable},
    interval::Interval,
    ray::Ray,
    utils::{INFINITY, degrees_to_radians, random_double, random_in_unit_disk, vec3_mul},
};

#[derive(Default)]
pub struct Camera {
    pub aspect_ratio: f32,
    pub image_width: u32,
    pub samples_per_pixel: u32,
    pub max_depth: u32,

    pub vfov: f32,
    pub look_from: Vector3<f32>,
    pub look_at: Vector3<f32>,
    pub vup: Vector3<f32>,

    pub defocus_angle: f32,
    pub focus_dst: f32,

    image_height: u32,
    center: Vector3<f32>,

    pixel_00_loc: Vector3<f32>,
    pixel_delta_u: Vector3<f32>,
    pixel_delta_v: Vector3<f32>,
    pixel_samples_scale: f32,

    u: Vector3<f32>,
    v: Vector3<f32>,
    w: Vector3<f32>,

    defocus_disk_u: Vector3<f32>,
    defocus_disk_v: Vector3<f32>,
}

impl Camera {
    pub fn new() -> Self {
        Self {
            aspect_ratio: 1.0,
            image_width: 100,
            samples_per_pixel: 10,
            max_depth: 10,

            vfov: 90.0,
            look_from: Vector3::zeros(),
            look_at: Vector3::new(0.0, 0.0, -1.0),
            vup: Vector3::new(0.0, 1.0, 0.0),

            defocus_angle: 0.0,
            focus_dst: 10.0,

            ..Default::default()
        }
    }

    pub fn render(&mut self, world: &dyn Hittable) {
        self.initialize();

        let file = File::create("image.ppm").unwrap();
        let mut writer = BufWriter::new(file);

        writeln!(&mut writer, "P3").unwrap();
        writeln!(&mut writer, "{} {}", self.image_width, self.image_height).unwrap();
        writeln!(&mut writer, "255").unwrap();

        for j in 0..self.image_height {
            log::info!("Scanlines remaining: {}", self.image_height - j);

            for i in 0..self.image_width {
                let mut pixel_color = Vector3::new(0.0, 0.0, 0.0);
                for _ in 0..self.samples_per_pixel {
                    let r = self.get_ray(i, j);
                    pixel_color += self.ray_color(&r, self.max_depth, world)
                }

                write_color(&mut writer, self.pixel_samples_scale * pixel_color).unwrap();
            }
        }
        log::info!("Done");
    }

    fn initialize(&mut self) {
        self.center = self.look_from;

        self.image_height = {
            let h = self.image_width as f32 / self.aspect_ratio;
            let h = h as u32;
            if h < 1 { 1 } else { h }
        };
        self.pixel_samples_scale = 1.0 / self.samples_per_pixel as f32;

        let theta = degrees_to_radians(self.vfov);
        let h = (theta / 2.0).tan();
        let viewport_height = 2.0 * h * self.focus_dst;
        let viewport_width = viewport_height * (self.image_width as f32 / self.image_height as f32);

        self.w = (self.look_from - self.look_at).normalize();
        self.u = self.vup.cross(&self.w).normalize();
        self.v = self.w.cross(&self.u);

        let viewport_u = viewport_width * self.u;
        let viewport_v = viewport_height * -self.v;

        self.pixel_delta_u = viewport_u / self.image_width as f32;
        self.pixel_delta_v = viewport_v / self.image_height as f32;

        let viewport_upper_left =
            self.center - self.focus_dst * self.w - viewport_u / 2.0 - viewport_v / 2.0;
        self.pixel_00_loc = viewport_upper_left + 0.5 * (self.pixel_delta_u + self.pixel_delta_v);

        let defocus_radius = self.focus_dst * degrees_to_radians(self.defocus_angle / 2.0).tan();
        self.defocus_disk_u = self.u * defocus_radius;
        self.defocus_disk_v = self.v * defocus_radius;
    }

    fn ray_color(&self, r: &Ray, depth: u32, world: &dyn Hittable) -> Vector3<f32> {
        if depth <= 0 {
            return Vector3::zeros();
        }

        let mut rec = HitRecord::new();
        let interval = Interval {
            min: 0.001,
            max: INFINITY,
        };

        if world.hit(&r, interval, &mut rec) {
            if let Some(ref mat) = rec.mat {
                let mut scattered = Ray::default();
                let mut attenuation: Vector3<f32> = Vector3::zeros();
                if mat.scatter(r, &rec, &mut attenuation, &mut scattered) {
                    return vec3_mul(&attenuation, &self.ray_color(&scattered, depth - 1, world));
                } else {
                    return Vector3::zeros();
                }
            }
        }

        // Background color
        let unit_direction = r.direction().normalize();
        let a = 0.5 * (unit_direction.y + 1.0);
        (1.0 - a) * Vector3::new(1.0, 1.0, 1.0) + a * Vector3::new(0.5, 0.7, 1.0)
    }

    fn get_ray(&self, i: u32, j: u32) -> Ray {
        let offset = self.sample_square();
        let pixel_sample = self.pixel_00_loc
            + ((i as f32 + offset.x) * self.pixel_delta_u)
            + ((j as f32 + offset.y) * self.pixel_delta_v);

        let ray_origin = if self.defocus_angle <= 0.0 {
            self.center
        } else {
            self.defocus_disk_sample()
        };
        let ray_direction = pixel_sample - ray_origin;

        Ray::new(ray_origin, ray_direction)
    }

    fn sample_square(&self) -> Vector3<f32> {
        Vector3::new(random_double() - 0.5, random_double() - 0.5, 0.0)
    }

    fn defocus_disk_sample(&self) -> Vector3<f32> {
        let p = random_in_unit_disk();
        self.center + (p.x * self.defocus_disk_u) + (p.y * self.defocus_disk_v)
    }
}
