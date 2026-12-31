/// Pegas berbasis waktu nyata; target boleh diganti kapan saja (interruptible).
#[derive(Clone, Copy)]
pub struct Spring {
    pub value: f32,
    pub target: f32,
    velocity: f32,
    stiffness: f32,
    damping: f32,
}

impl Spring {
    pub fn new(value: f32, stiffness: f32, damping: f32) -> Self {
        Self {
            value,
            target: value,
            velocity: 0.0,
            stiffness,
            damping,
        }
    }

    /// Maju `dt` detik. Mengembalikan true selama masih bergerak.
    pub fn step(&mut self, dt: f32) -> bool {
        let mut left = dt.clamp(0.0, 0.1);
        while left > 0.0 {
            let h = left.min(1.0 / 240.0);
            let force = (self.target - self.value) * self.stiffness - self.velocity * self.damping;
            self.velocity += force * h;
            self.value += self.velocity * h;
            left -= h;
        }
        if (self.target - self.value).abs() < 0.002 && self.velocity.abs() < 0.02 {
            self.snap();
            return false;
        }
        true
    }

    pub fn snap(&mut self) {
        self.value = self.target;
        self.velocity = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(hz: u32, secs: f32) -> f32 {
        let mut s = Spring::new(0.0, 300.0, 26.0);
        s.target = 100.0;
        for _ in 0..(hz as f32 * secs) as u32 {
            s.step(1.0 / hz as f32);
        }
        s.value
    }

    #[test]
    fn same_motion_across_refresh_rates() {
        assert!((run(60, 0.2) - run(144, 0.2)).abs() < 2.0);
    }

    #[test]
    fn settles_on_target() {
        assert_eq!(run(60, 3.0), 100.0);
    }
}
