pub const FOCUS_SECS: f32 = 25.0 * 60.0;

pub struct Focus {
    pub left: f32,
    pub running: bool,
}

impl Focus {
    pub fn new() -> Self {
        Self {
            left: FOCUS_SECS,
            running: false,
        }
    }
    /// true tepat saat sesi selesai.
    pub fn tick(&mut self, dt: f32) -> bool {
        if !self.running {
            return false;
        }
        self.left -= dt;
        if self.left > 0.0 {
            return false;
        }
        *self = Self::new();
        true
    }
    pub fn label(&self) -> String {
        let s = self.left.ceil() as u32;
        format!("{:02}:{:02}", s / 60, s % 60)
    }
}

/// Satu notifikasi aktif; prioritas rendah tidak boleh menimpa yang tinggi.
#[derive(Default)]
pub struct Toast {
    text: String,
    priority: u8,
    until: f32,
}

impl Toast {
    pub fn push(&mut self, priority: u8, text: String, now: f32) {
        if now >= self.until || priority >= self.priority {
            *self = Self {
                text,
                priority,
                until: now + 2.5,
            };
        }
    }
    pub fn text(&self, now: f32) -> &str {
        if now < self.until {
            &self.text
        } else {
            ""
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_finishes_once() {
        let mut f = Focus::new();
        assert!(!f.tick(9999.0));
        f.running = true;
        assert!(f.tick(FOCUS_SECS) && !f.running);
        assert_eq!(f.label(), "25:00");
    }

    #[test]
    fn toast_priority_and_expiry() {
        let mut t = Toast::default();
        t.push(3, "baterai".into(), 0.0);
        t.push(1, "volume".into(), 1.0);
        assert_eq!(t.text(1.0), "baterai");
        assert_eq!(t.text(3.0), "");
    }
}
