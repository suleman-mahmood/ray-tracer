use std::sync::Arc;

use nalgebra::Vector3;

use crate::{
    hittable::{self, Hittable},
    interval::Interval,
    material::Material,
    ray,
};

#[derive(Clone)]
pub struct Sphere {
    center: Vector3<f32>,
    radius: f32,
    mat: Arc<dyn Material>,
}

impl Sphere {
    pub fn new(center: Vector3<f32>, radius: f32, mat: Arc<dyn Material>) -> Self {
        Self {
            center: center,
            radius: radius.max(0.0),
            mat,
        }
    }
}

impl Hittable for Sphere {
    fn hit(&self, r: &ray::Ray, ray_t: Interval, rec: &mut hittable::HitRecord) -> bool {
        let dir = r.direction();

        let oc = self.center - r.origin();
        let a = dir.norm_squared();
        let h = dir.dot(&oc);
        let c = oc.norm_squared() - self.radius * self.radius;

        let discriminant = h.mul_add(h, -a * c);
        if discriminant < 0.0 {
            return false;
        }
        let sqrtd = discriminant.sqrt();

        let root = {
            let r1 = (h - sqrtd) / a;
            let r2 = (h + sqrtd) / a;
            if ray_t.surrounds(r1) {
                r1
            } else if ray_t.surrounds(r2) {
                r2
            } else {
                return false;
            }
        };

        rec.t = root;
        rec.p = r.at(rec.t);
        let outward_normal = (rec.p - self.center) / self.radius;
        rec.set_face_normal(r, &outward_normal);
        rec.mat = Some(self.mat.clone());

        true
    }
}
