use windows_sys::Win32::{
    Foundation::*, Graphics::Gdi::*, System::SystemInformation::GetTickCount,
    System::Threading::CreateMutexW, UI::Input::KeyboardAndMouse::*, UI::WindowsAndMessaging::*,
};

pub fn single_instance() -> bool {
    let name: Vec<u16> = "Local\\phyIsland\0".encode_utf16().collect();
    // SAFETY: nama diakhiri NUL; handle sengaja hidup sampai proses selesai.
    unsafe {
        let h = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        !h.is_null() && GetLastError() != ERROR_ALREADY_EXISTS
    }
}

pub fn cursor() -> (i32, i32) {
    let mut p = POINT { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut p) };
    (p.x, p.y)
}

pub fn idle_seconds() -> f32 {
    let mut i = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    unsafe {
        if GetLastInputInfo(&mut i) == 0 {
            return 0.0;
        }
        GetTickCount().wrapping_sub(i.dwTime) as f32 / 1000.0
    }
}

/// Persegi monitor yang memuat titik; jatuh ke monitor utama bila sudah dicabut.
pub fn monitor_rect((x, y): (i32, i32)) -> RECT {
    let mut mi: MONITORINFO = unsafe { std::mem::zeroed() };
    mi.cbSize = size_of::<MONITORINFO>() as u32;
    unsafe {
        GetMonitorInfoW(
            MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTOPRIMARY),
            &mut mi,
        )
    };
    mi.rcMonitor
}

/// Sembunyikan dari taskbar dan jangan rebut fokus.
pub fn make_overlay(hwnd: HWND) {
    unsafe {
        ShowWindow(hwnd, SW_HIDE);
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) & !(WS_EX_APPWINDOW as isize);
        SetWindowLongPtrW(
            hwnd,
            GWL_EXSTYLE,
            ex | (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) as isize,
        );
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
}

/// Potong jendela mengikuti island agar area kosong tembus klik.
pub fn clip(hwnd: HWND, [l, t, r, b, radius]: [i32; 5]) {
    unsafe {
        let rgn = CreateRoundRectRgn(l, t, r + 1, b + 1, radius * 2, radius * 2);
        // Bila berhasil, sistem mengambil alih region.
        if SetWindowRgn(hwnd, rgn, 1) == 0 {
            DeleteObject(rgn);
        }
    }
}

/// (persen, tersambung listrik); None bila tidak ada baterai.
pub fn battery() -> Option<(u8, bool)> {
    use windows_sys::Win32::System::Power::*;
    let mut p: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    let ok = unsafe { GetSystemPowerStatus(&mut p) } != 0;
    (ok && p.BatteryFlag & 128 == 0 && p.BatteryLifePercent <= 100)
        .then_some((p.BatteryLifePercent, p.ACLineStatus == 1))
}

pub fn fullscreen_active() -> bool {
    use windows_sys::Win32::UI::Shell::*;
    let mut s = 0;
    let ok = unsafe { SHQueryUserNotificationState(&mut s) } >= 0;
    ok && [
        QUNS_BUSY,
        QUNS_RUNNING_D3D_FULL_SCREEN,
        QUNS_PRESENTATION_MODE,
    ]
    .contains(&s)
}

pub fn set_visible(hwnd: HWND, visible: bool) {
    unsafe { ShowWindow(hwnd, if visible { SW_SHOWNOACTIVATE } else { SW_HIDE }) };
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

pub fn error_dialog(text: &str) {
    let (t, c) = (wide(text), wide("phyIsland"));
    // SAFETY: kedua string diakhiri NUL.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            t.as_ptr(),
            c.as_ptr(),
            MB_OK | MB_ICONERROR | MB_SETFOREGROUND,
        )
    };
}

pub fn open(target: &str) {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    let (verb, file) = (wide("open"), wide(target));
    let null = std::ptr::null();
    let r = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            null,
            null,
            SW_SHOWNORMAL,
        )
    };
    if r as usize <= 32 {
        error_dialog(&format!("Tidak bisa membuka:\n{target}"));
    }
}

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";

pub fn startup_enabled() -> bool {
    use windows_sys::Win32::System::Registry::*;
    let (key, name) = (wide(RUN_KEY), wide("phyIsland"));
    let null = std::ptr::null_mut();
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            null,
            null.cast(),
            null.cast(),
        ) == 0
    }
}

/// Hanya HKCU, tanpa hak admin, dan hanya atas permintaan pengguna.
pub fn set_startup(on: bool) {
    use windows_sys::Win32::System::Registry::*;
    let (key, name) = (wide(RUN_KEY), wide("phyIsland"));
    let code = if on {
        let Ok(exe) = std::env::current_exe() else {
            return;
        };
        let value = wide(&format!("\"{}\"", exe.display()));
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                REG_SZ,
                value.as_ptr().cast(),
                (value.len() * 2) as u32,
            )
        }
    } else {
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()) }
    };
    if code != 0 {
        error_dialog(&format!("Gagal mengubah startup (kode {code})."));
    }
}
