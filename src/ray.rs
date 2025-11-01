use nalgebra::Vector3;

#[derive(Default)]
pub struct Ray {
    orig: Vector3<f32>,
    dir: Vector3<f32>,
}

impl Ray {
    pub fn new(origin: Vector3<f32>, direction: Vector3<f32>) -> Self {
        Self {
            orig: origin,
            dir: direction,
        }
    }

    #[inline]
    pub fn origin(&self) -> Vector3<f32> {
        self.orig
    }

    #[inline]
    pub fn direction(&self) -> Vector3<f32> {
        self.dir
    }

    #[inline]
    pub fn at(&self, t: f32) -> Vector3<f32> {
        return self.orig + (t * self.dir);
    }
}
