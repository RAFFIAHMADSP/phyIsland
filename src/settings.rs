use std::{fs, io::Write, path::PathBuf};

fn dir() -> PathBuf {
    let d =
        PathBuf::from(std::env::var_os("APPDATA").unwrap_or_else(|| ".".into())).join("phyIsland");
    let _ = fs::create_dir_all(&d);
    d
}

pub fn log(msg: &str) {
    if let Ok(mut f) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir().join("log.txt"))
    {
        let _ = writeln!(f, "{msg}");
    }
}

#[derive(Default)]
pub struct Settings {
    pub theme: usize,
    /// Titik di monitor pilihan; (0,0) = monitor utama.
    pub monitor: (i32, i32),
    pub reduce_motion: bool,
    pub auto_hide: bool,
    /// 0 rendah, 1 normal, 2 tinggi.
    pub sensitivity: usize,
}

impl Settings {
    pub fn load() -> Self {
        let text = fs::read_to_string(dir().join("settings.txt")).unwrap_or_default();
        let mut s = Self {
            sensitivity: 1,
            ..Self::default()
        };
        for (k, v) in text.lines().filter_map(|l| l.split_once('=')) {
            let n: i32 = v.trim().parse().unwrap_or(0);
            match k {
                "sensitivity" => s.sensitivity = n.clamp(0, 2) as usize,
                "theme" => s.theme = n.clamp(0, 2) as usize,
                "monitor_x" => s.monitor.0 = n,
                "monitor_y" => s.monitor.1 = n,
                "reduce_motion" => s.reduce_motion = n != 0,
                "auto_hide" => s.auto_hide = n != 0,
                _ => {}
            }
        }
        s
    }

    pub fn save(&self) {
        let extra = format!("sensitivity={}\n", self.sensitivity);
        let text = format!(
            "theme={}\nmonitor_x={}\nmonitor_y={}\nreduce_motion={}\nauto_hide={}\n",
            self.theme,
            self.monitor.0,
            self.monitor.1,
            self.reduce_motion as u8,
            self.auto_hide as u8
        );
        if let Err(e) = fs::write(dir().join("settings.txt"), text + &extra) {
            log(&format!("simpan settings: {e}"));
        }
    }
}

/// Satu path per baris; file ini hanya diubah pengguna.
pub fn favorites_path() -> PathBuf {
    let path = dir().join("favorites.txt");
    if !path.exists() {
        let _ = fs::write(&path, "");
    }
    path
}

pub fn favorites() -> Vec<String> {
    let text = fs::read_to_string(favorites_path()).unwrap_or_default();
    text.lines()
        .map(|l| l.trim().trim_matches('"').to_string())
        .filter(|l| !l.is_empty())
        .take(8)
        .collect()
}
