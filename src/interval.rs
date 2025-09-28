use crate::utils::INFINITY;

pub struct Interval {
    pub min: f32,
    pub max: f32,
}

impl Interval {
    pub fn new() -> Self {
        Self {
            min: INFINITY,
            max: -INFINITY,
        }
    }

    pub fn size(&self) -> f32 {
        self.max - self.min
    }

    pub fn containts(&self, x: f32) -> bool {
        x >= self.min && x <= self.max
    }

    pub fn surrounds(&self, x: f32) -> bool {
        x > self.min && x < self.max
    }

    pub fn clamp(&self, x: f32) -> f32 {
        match x {
            x if x < self.min => self.min,
            x if x > self.max => self.max,
            _ => x,
        }
    }
}

pub const EMPTY: Interval = Interval {
    min: INFINITY,
    max: -INFINITY,
};

pub const UNIVERSE: Interval = Interval {
    min: -INFINITY,
    max: INFINITY,
};
