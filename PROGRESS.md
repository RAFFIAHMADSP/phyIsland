# Progres phyIsland

Basis: kode tahap 1 (dulu GlassIsland). Data kini di %APPDATA%\phyIsland.

## Selesai di kode, BELUM diuji di Windows
- Tahap 1: island, glass fallback, robot, pegas, tray, 3 tema, pindah monitor.
- Tahap 2: baterai, volume, media, Pomodoro, prioritas notifikasi, mata focused/excited.
- Tahap 3 (sebagian): auto-hide fullscreen.

## Verifikasi (cross-build Linux, Rust 1.101, x86_64-pc-windows-gnu)
- 6 tes logika lolos; build release lolos.
- PE: ASLR, DEP, high-entropy VA aktif; hanya mengimpor DLL sistem.
- cargo-audit 0.22.1: tanpa vulnerability, 7 peringatan (antara lain crate unmaintained dari Slint).
- Belum: tanda tangan digital, Control Flow Guard, pindai antivirus, uji jalan di Windows.

## Sesi terakhir
- Dialog error startup (termasuk panic) + log.
- Manifest tersemat: asInvoker, Windows 10/11, PerMonitorV2.
- Tray: startup opt-in (HKCU Run), sensitivitas mata, favorit (favorites.txt, maks. 8).
- scripts/sign.ps1, .github/workflows/windows.yml (build native MSVC, belum pernah dijalankan).
- Build GNU + verifikasi diulang: lolos.

## Audit kompatibilitas (statis)
- x64, Windows 10 1809+ / 11. ARM64 lewat emulasi belum diuji.
- femtovg butuh driver OpenGL; VM/RDP bisa gagal. Alternatif manual: SLINT_BACKEND=winit-software
  (transparansi belum diuji).
- Tanpa runtime MinGW/VC++; impor comctl32 hanya fungsi subclass.

## Signing
- Exe masih NotSigned. Perlu sertifikat OV/EV dari CA komersial (kunci di token/HSM), lalu scripts/sign.ps1.
- Azure Artifact Signing public trust: organisasi AS/Kanada/UE/UK, individu AS/Kanada.
- Jika open source, SignPath Foundation bisa dicek (syaratnya belum saya verifikasi).
- Tanda tangan tidak menjamin SmartScreen langsung diam; reputasi perlu waktu.
- Jangan pakai self-signed untuk distribusi atau minta pengguna mematikan SmartScreen.

## Belum dibuat (lanjutkan dari sini)
1. File shelf, clipboard opt-in.
2. USB/Bluetooth.
3. Accent, light/dark, posisi, ukuran.
4. Artwork media, visualizer, backdrop DWM, vsync.

## Cek di Windows
Dialog error (mis. SLINT_BACKEND=salah), startup setelah login ulang, favorit, transparansi, tray,
klik tembus, DPI/multi-monitor, scroll volume, media, charger, timer, fullscreen, CPU idle.
