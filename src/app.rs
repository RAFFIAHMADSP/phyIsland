use crate::features::{Focus, Toast};
use crate::system::{self, Command, Status};
use crate::{motion::Spring, robot, settings::Settings, win};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::{Color, ComponentHandle, PhysicalPosition, Timer, TimerMode};
use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, Instant},
};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIconBuilder};

slint::include_modules!();

const THEMES: [[u32; 3]; 3] = [
    [0x10131c, 0x63e6ff, 0xa78bfa], // Midnight
    [0x0d1b1f, 0x5eead4, 0xf0a6ca], // Aurora
    [0x1d2838, 0xcfe4ff, 0x7aa7e8], // Ice
];

fn apply_theme(ui: &Island, i: usize) {
    let [b, a, c] = THEMES[i].map(|v| Color::from_argb_encoded(0xff00_0000 | v));
    ui.set_base(b);
    ui.set_accent(a);
    ui.set_accent2(c);
}

fn tray_icon() -> Icon {
    let mut px = vec![0u8; 32 * 32 * 4];
    for (i, p) in px.chunks_mut(4).enumerate() {
        let (x, y) = (i % 32, i / 32);
        if (8..24).contains(&y) {
            let eye = (10..22).contains(&y) && ((8..13).contains(&x) || (19..24).contains(&x));
            p.copy_from_slice(if eye {
                &[0x63, 0xe6, 0xff, 255]
            } else {
                &[16, 19, 28, 255]
            });
        }
    }
    Icon::from_rgba(px, 32, 32).expect("ukuran ikon tetap")
}

struct State {
    start: Instant,
    last: Instant,
    clicked: Instant,
    hovered_at: Instant,
    expanded: bool,
    hwnd: Option<*mut core::ffi::c_void>,
    region: [i32; 5],
    position: (i32, i32),
    // lebar, tinggi, buka, pandang x, pandang y, senang, kelopak
    s: [Spring; 7],
    blink: robot::Blink,
    settings: Settings,
    focus: Focus,
    toast: Toast,
    commands: std::sync::mpsc::Sender<Command>,
    status: std::sync::Arc<std::sync::Mutex<Status>>,
    volume: Option<u8>,
    battery: Option<(u8, bool)>,
    plugged_at: Instant,
    polled: Instant,
    hidden: bool,
}

fn poll(st: &mut State, now: Instant, t: f32) {
    let volume = st.status.lock().ok().and_then(|s| s.volume);
    if let (Some(old), Some(new)) = (st.volume, volume) {
        if old != new {
            st.toast.push(1, format!("Volume {new}%"), t);
        }
    }
    st.volume = volume;
    if (now - st.polled).as_secs_f32() < 1.0 {
        return;
    }
    st.polled = now;
    let battery = win::battery();
    if let (Some((old, was)), Some((p, ac))) = (st.battery, battery) {
        if ac && !was {
            st.plugged_at = now;
            st.toast.push(2, format!("Mengisi daya {p}%"), t);
        } else if !ac && p <= 20 && old > 20 {
            st.toast.push(3, format!("Baterai lemah {p}%"), t);
        }
    }
    st.battery = battery;
    if let Some(hwnd) = st.hwnd {
        let hide = st.settings.auto_hide && win::fullscreen_active();
        if hide != st.hidden {
            st.hidden = hide;
            win::set_visible(hwnd, !hide);
        }
    }
}

/// Satu frame. Mengembalikan true bila masih ada gerak.
fn tick(ui: &Island, st: &mut State) -> bool {
    let now = Instant::now();
    let dt = (now - st.last).as_secs_f32();
    st.last = now;
    if st.hwnd.is_none() {
        if let Ok(h) = ui.window().window_handle().window_handle() {
            if let RawWindowHandle::Win32(h) = h.as_raw() {
                let hwnd = h.hwnd.get() as *mut core::ffi::c_void;
                win::make_overlay(hwnd);
                st.hwnd = Some(hwnd);
            }
        }
    }

    let t = (now - st.start).as_secs_f32();
    if st.focus.tick(dt) {
        st.toast.push(3, "Sesi fokus selesai".into(), t);
    }
    poll(st, now, t);
    let (cx, cy) = win::cursor();
    let [l, top, r, bottom, _] = st.region;
    let (lx, ly) = (cx - st.position.0, cy - st.position.1);
    let hover = !st.hidden && lx >= l && lx < r && ly >= top && ly < bottom;
    if hover {
        st.hovered_at = now;
    } else if st.expanded && (now - st.hovered_at).as_secs_f32() > 1.8 {
        st.expanded = false;
    }
    let mood = robot::mood(
        hover,
        (now - st.clicked).as_secs_f32(),
        win::idle_seconds(),
        st.focus.running,
        (now - st.plugged_at).as_secs_f32(),
    );

    let scale = ui.window().scale_factor();
    let mon = win::monitor_rect(st.settings.monitor);
    let pos = ((mon.left + mon.right - (420.0 * scale) as i32) / 2, mon.top);
    if pos != st.position {
        st.position = pos;
        ui.window()
            .set_position(PhysicalPosition::new(pos.0, pos.1));
    }
    let (gx, gy) = robot::gaze(
        (cx - (pos.0 + (210.0 * scale) as i32)) as f32 / scale,
        (cy - (pos.1 + (28.0 * scale) as i32)) as f32 / scale,
        [0.5, 1.0, 2.0][st.settings.sensitivity],
    );
    let asleep = mood == robot::Mood::Sleep;
    let lid = match mood {
        robot::Mood::Sleep => 0.12,
        robot::Mood::Curious => 1.15,
        robot::Mood::Excited => 1.3,
        robot::Mood::Focused => 0.6,
        _ => 1.0,
    };
    let (w, h) = if st.expanded {
        (360.0, 226.0)
    } else if !st.toast.text(t).is_empty() {
        (240.0, 58.0)
    } else if hover {
        (156.0, 40.0)
    } else {
        (128.0, 36.0)
    };
    let targets = [
        w,
        h,
        st.expanded as i32 as f32,
        if asleep { 0.0 } else { gx * 7.0 },
        if asleep { 2.0 } else { gy * 3.0 },
        (mood == robot::Mood::Happy) as i32 as f32,
        lid,
    ];
    let mut moving = false;
    for (spring, target) in st.s.iter_mut().zip(targets) {
        // Abaikan getaran sub-piksel agar idle benar-benar diam.
        if (target - spring.target).abs() > 0.01 {
            spring.target = target;
        }
        if st.settings.reduce_motion {
            spring.snap();
        } else {
            moving |= spring.step(dt);
        }
    }
    let blink = st.blink.openness(t);
    moving |= blink < 1.0;

    let [w, h, open, x, y, happy, lid] = st.s.map(|s| s.value);
    ui.set_iw(w);
    ui.set_ih(h);
    ui.set_open(open.clamp(0.0, 1.0));
    ui.set_gaze_x(x);
    ui.set_gaze_y(y);
    ui.set_happy(happy.clamp(0.0, 1.0));
    ui.set_lid(lid * blink);
    let title = st
        .status
        .lock()
        .map(|s| s.title.clone())
        .unwrap_or_default();
    let mut info = if title.is_empty() {
        "Tidak ada media".to_string()
    } else {
        title
    };
    if let Some((p, ac)) = st.battery {
        info = format!("{p}%{}  |  {info}", if ac { " ⚡" } else { "" });
    }
    ui.set_mood(info.into());
    ui.set_toast(st.toast.text(t).into());
    let verb = if st.focus.running {
        "Jeda"
    } else if st.focus.left < crate::features::FOCUS_SECS {
        "Lanjut"
    } else {
        "Fokus"
    };
    ui.set_timer_label(format!("{verb} {}", st.focus.label()).into());
    if let Some(hwnd) = st.hwnd {
        let p = |v: f32| (v * scale).round() as i32;
        // 10 px margin bayangan di sekeliling island.
        let region = [
            p(200.0 - w / 2.0),
            0,
            p(220.0 + w / 2.0),
            p(h + 23.0),
            p((h / 2.0).min(30.0) + 10.0),
        ];
        if region != st.region {
            st.region = region;
            win::clip(hwnd, region);
        }
    }
    moving
}

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let ui = Island::new()?;
    let settings = Settings::load();
    let (commands, status) = system::spawn();
    apply_theme(&ui, settings.theme);

    let menu = Menu::new();
    let theme = MenuItem::new("Ganti tema", true, None);
    let monitor = MenuItem::new("Pindah ke monitor kursor", true, None);
    let motion = MenuItem::new("Animasi: hidup/mati", true, None);
    let hide = MenuItem::new("Sembunyi saat fullscreen: hidup/mati", true, None);
    let quit = MenuItem::new("Keluar", true, None);
    menu.append_items(&[&theme, &monitor, &motion, &hide])?;
    let extras = crate::extras::Extras::new(&menu)?;
    menu.append_items(&[&PredefinedMenuItem::separator(), &quit])?;
    // Tanpa ikon tray aplikasi tidak bisa ditutup, jadi kegagalan di sini fatal.
    let _tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("phyIsland")
        .with_icon(tray_icon())
        .build()?;

    let now = Instant::now();
    let state = Rc::new(RefCell::new(State {
        start: now,
        last: now,
        clicked: now - Duration::from_secs(9),
        hovered_at: now,
        expanded: false,
        hwnd: None,
        region: [0; 5],
        position: (i32::MIN, 0),
        s: [
            Spring::new(128.0, 320.0, 25.0),
            Spring::new(36.0, 280.0, 22.0),
            Spring::new(0.0, 220.0, 27.0),
            Spring::new(0.0, 180.0, 22.0),
            Spring::new(0.0, 180.0, 22.0),
            Spring::new(0.0, 300.0, 30.0),
            Spring::new(1.0, 200.0, 24.0),
        ],
        blink: robot::Blink::new(std::process::id()),
        settings,
        focus: Focus::new(),
        toast: Toast::default(),
        commands,
        status,
        volume: None,
        battery: None,
        plugged_at: now - Duration::from_secs(9),
        polled: now - Duration::from_secs(9),
        hidden: false,
    }));

    let st = state.clone();
    ui.on_action(move |i| {
        let mut s = st.borrow_mut();
        match i {
            0 => drop(s.commands.send(Command::Previous)),
            1 => drop(s.commands.send(Command::PlayPause)),
            2 => drop(s.commands.send(Command::Next)),
            3 => s.focus.running = !s.focus.running,
            _ => s.focus = Focus::new(),
        }
    });
    let st = state.clone();
    ui.on_scroll(move |d| drop(st.borrow().commands.send(Command::Volume(d as f32 * 0.02))));

    let st = state.clone();
    ui.on_toggle(move || {
        let mut s = st.borrow_mut();
        s.expanded = !s.expanded;
        s.clicked = Instant::now();
        s.hovered_at = s.clicked;
    });
    let (st, weak) = (state.clone(), ui.as_weak());
    ui.on_theme(move |i| {
        if let Some(ui) = weak.upgrade() {
            let mut s = st.borrow_mut();
            s.settings.theme = (i.max(0) as usize).min(2);
            apply_theme(&ui, s.settings.theme);
            s.settings.save();
        }
    });

    let timer = Rc::new(Timer::default());
    let (t, weak) = (Rc::downgrade(&timer), ui.as_weak());
    let ids = [
        theme.id().clone(),
        monitor.id().clone(),
        motion.id().clone(),
        quit.id().clone(),
        hide.id().clone(),
    ];
    timer.start(TimerMode::Repeated, Duration::from_millis(16), move || {
        let Some(ui) = weak.upgrade() else { return };
        while let Ok(e) = MenuEvent::receiver().try_recv() {
            if e.id == ids[0] {
                let next = (state.borrow().settings.theme + 1) % 3;
                ui.invoke_theme(next as i32);
            } else if e.id == ids[1] {
                let mut s = state.borrow_mut();
                s.settings.monitor = win::cursor();
                s.settings.save();
            } else if e.id == ids[2] {
                let mut s = state.borrow_mut();
                s.settings.reduce_motion = !s.settings.reduce_motion;
                s.settings.save();
            } else if e.id == ids[4] {
                let mut s = state.borrow_mut();
                s.settings.auto_hide = !s.settings.auto_hide;
                s.settings.save();
            } else if e.id != ids[3] {
                extras.handle(&e.id, &mut state.borrow_mut().settings);
            } else {
                let _ = slint::quit_event_loop();
            }
        }
        let moving = tick(&ui, &mut state.borrow_mut());
        // Cepat saat bergerak; 12,5 Hz saat diam (kursor dan kedip).
        if let Some(t) = t.upgrade() {
            let next = Duration::from_millis(if moving { 7 } else { 80 });
            if t.interval() != next {
                t.set_interval(next);
            }
        }
    });

    ui.run()?;
    Ok(())
}
