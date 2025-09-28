use crate::{
    hittable::{self, HitRecord, Hittable},
    interval::Interval,
};

pub struct HittableList<'a> {
    pub objects: Vec<&'a dyn Hittable>,
}

impl<'a> HittableList<'a> {
    pub fn new() -> Self {
        Self {
            objects: Vec::new(),
        }
    }

    pub fn add(&mut self, object: &'a dyn Hittable) {
        self.objects.push(object);
    }

    pub fn clear(&mut self) {
        self.objects.clear();
    }
}

impl<'a> Hittable for HittableList<'a> {
    fn hit(&self, r: &crate::ray::Ray, ray_t: Interval, rec: &mut hittable::HitRecord) -> bool {
        let mut hit_anything: bool = false;
        let mut closed_so_far = ray_t.max;

        for object in &self.objects {
            let mut temp_rec = HitRecord::new();
            let interval = Interval {
                min: ray_t.min,
                max: closed_so_far,
            };

            if object.hit(r, interval, &mut temp_rec) {
                hit_anything = true;
                closed_so_far = temp_rec.t;
                *rec = temp_rec;
            }
        }

        hit_anything
    }
}
