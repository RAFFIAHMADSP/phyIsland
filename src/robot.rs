#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    Idle,
    Curious,
    Happy,
    Sleep,
    Focused,
    Excited,
}

const BLINK: f32 = 0.16;

pub fn mood(
    hover: bool,
    since_click: f32,
    since_input: f32,
    focused: bool,
    since_plug: f32,
) -> Mood {
    if since_plug < 3.0 {
        Mood::Excited
    } else if since_click < 1.1 {
        Mood::Happy
    } else if hover {
        Mood::Curious
    } else if focused {
        Mood::Focused
    } else if since_input > 60.0 {
        Mood::Sleep
    } else {
        Mood::Idle
    }
}

/// Arah pandang ternormalisasi (-1..1) dengan jenuh halus.
pub fn gaze(dx: f32, dy: f32, sensitivity: f32) -> (f32, f32) {
    let k = sensitivity / 450.0;
    ((dx * k).tanh(), (dy * k).tanh())
}

pub struct Blink {
    next: f32,
    seed: u32,
}

impl Blink {
    pub fn new(seed: u32) -> Self {
        Self {
            next: 2.0,
            seed: seed | 1,
        }
    }

    /// Bukaan kelopak 0..1 pada waktu `now` (detik).
    pub fn openness(&mut self, now: f32) -> f32 {
        let t = now - self.next;
        if t >= BLINK {
            self.seed ^= self.seed << 13;
            self.seed ^= self.seed >> 17;
            self.seed ^= self.seed << 5;
            self.next = now + 2.0 + (self.seed % 4000) as f32 / 1000.0;
            1.0
        } else if t >= 0.0 {
            (1.0 - 2.0 * t / BLINK).abs()
        } else {
            1.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mood_priority() {
        assert_eq!(mood(true, 0.2, 99.0, false, 9.0), Mood::Happy);
        assert_eq!(mood(true, 9.0, 99.0, false, 9.0), Mood::Curious);
        assert_eq!(mood(false, 9.0, 99.0, false, 9.0), Mood::Sleep);
    }

    #[test]
    fn gaze_is_bounded_and_blink_reopens() {
        let (x, y) = gaze(1e6, -1e6, 1.0);
        assert!(x <= 1.0 && y >= -1.0);
        let mut b = Blink::new(7);
        assert!(b.openness(2.08) < 0.1);
        assert_eq!(b.openness(2.2), 1.0);
    }
}
