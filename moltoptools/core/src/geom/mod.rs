use nalgebra::Vector3;

pub struct Point {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Point {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x: x, y: y, z: z }
    }

    pub fn empty() -> Self {
        Self { x: 0_f32, y: 0_f32, z: 0_f32 }
    }

    pub fn as_vec(&self) -> Vector3<f32> {
        return Vector3::new(self.x, self.y, self.z)
    }

    pub fn translate(&mut self, offset: Vector3<f32>) {
        self.x += offset[0];
        self.y += offset[1];
        self.z += offset[2];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_point_constructor() {
        let _p = Point::new(0., 0., 0.);
    }

    #[test]
    fn test_point_translate() {
        let mut p = Point::new(0., 0., 0.);
        p.translate(Vector3::new(0., 1., 2.));
        assert!(p.x == 0_f32);
        assert!(p.y == 1_f32);
        assert!(p.z == 2_f32);
    }
}
