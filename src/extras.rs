//! Item tray tambahan: startup opt-in, sensitivitas mata, aplikasi favorit.
use crate::{settings, settings::Settings, win};
use std::path::Path;
use tray_icon::menu::{Menu, MenuId, MenuItem};

pub struct Extras {
    startup: MenuId,
    eyes: MenuId,
    edit: MenuId,
    favorites: Vec<(MenuId, String)>,
}

impl Extras {
    pub fn new(menu: &Menu) -> Result<Self, tray_icon::menu::Error> {
        let add = |label: &str| {
            let item = MenuItem::new(label, true, None);
            menu.append(&item).map(|_| item.id().clone())
        };
        let startup = add("Jalankan saat Windows mulai: hidup/mati")?;
        let eyes = add("Ganti sensitivitas mata")?;
        let edit = add("Edit favorit (mulai ulang setelahnya)")?;
        let mut favorites = Vec::new();
        for path in settings::favorites() {
            let name = Path::new(&path)
                .file_stem()
                .and_then(|n| n.to_str())
                .unwrap_or(&path);
            favorites.push((add(&format!("Buka {name}"))?, path.clone()));
        }
        Ok(Self {
            startup,
            eyes,
            edit,
            favorites,
        })
    }

    pub fn handle(&self, id: &MenuId, s: &mut Settings) {
        if *id == self.startup {
            win::set_startup(!win::startup_enabled());
        } else if *id == self.eyes {
            s.sensitivity = (s.sensitivity + 1) % 3;
            s.save();
        } else if *id == self.edit {
            win::open(&settings::favorites_path().to_string_lossy());
        } else if let Some((_, path)) = self.favorites.iter().find(|(i, _)| i == id) {
            win::open(path);
        }
    }
}
