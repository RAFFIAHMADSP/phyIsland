# phyIsland

Dynamic Island untuk Windows 11: Rust + Slint (femtovg/OpenGL).

## Build dan jalankan (Windows)
    rustup default stable
    cargo test
    cargo run --release
Butuh Visual Studio Build Tools (C++). Hasil: `target\release\phy-island.exe`.

## Pakai
- Arahkan kursor: island melebar, mata penasaran.
- Klik: buka panel dan pilih tema. Tertutup sendiri 1,8 detik setelah kursor keluar.
- Tidak ada input 60 detik: robot tidur.
- Ikon tray: ganti tema, pindah monitor, animasi hidup/mati, keluar.
- Data: `%APPDATA%\phyIsland\` (settings.txt, log.txt).

## Batasan saat ini
- Efek glass adalah fallback (tint, gradient, border, bayangan). Blur backdrop DWM belum dipasang.
- Potongan region Windows membuat area kosong tembus klik; tepinya bisa sedikit bergerigi.

## Fitur tahap 2
Baterai (pengisian, lemah ≤20%), volume (scroll di island), media (judul, ⏮ ⏯ ⏭), Pomodoro 25 menit,
auto-hide fullscreen (opt-in lewat tray).

## Build dari Linux dan distribusi
`./scripts/build-windows.sh` menghasilkan `dist/phy-island.exe` + `SHA256SUMS.txt`.
Exe belum ditandatangani. Sebelum rilis publik, tandatangani dengan sertifikat code signing
(`signtool sign /fd SHA256 /tr <timestamp-url> /td SHA256 phy-island.exe`), lalu buat ulang hash.
