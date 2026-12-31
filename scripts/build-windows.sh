#!/usr/bin/env bash
# Cross-build Linux -> Windows + pemeriksaan distribusi.
# Butuh: rustup target add x86_64-pc-windows-gnu; apt install gcc-mingw-w64-x86-64
set -euo pipefail
cd "$(dirname "$0")/.."
T=x86_64-pc-windows-gnu
for m in motion robot features; do
  rustc --test --edition 2021 "src/$m.rs" -o "/tmp/phy_$m" && "/tmp/phy_$m" -q
done
cargo build --release --locked --target $T
rm -rf dist && mkdir dist && cp target/$T/release/phy-island.exe dist/
info=$(x86_64-w64-mingw32-objdump -p dist/phy-island.exe)
grep -aq PerMonitorV2 dist/phy-island.exe || { echo "GAGAL: manifest tidak tersemat"; exit 1; }
echo "OK manifest"
for f in DYNAMIC_BASE NX_COMPAT HIGH_ENTROPY_VA; do
  grep -q "$f" <<<"$info" || { echo "GAGAL: $f tidak aktif"; exit 1; }
  echo "OK $f"
done
echo "DLL:"; grep 'DLL Name' <<<"$info" | awk '{print $3}' | sort -fu | tr '\n' ' '; echo
if grep -qiE 'DLL Name: (libgcc|libstdc|libwinpthread)' <<<"$info"; then echo "GAGAL: butuh DLL MinGW"; exit 1; fi
(cd dist && sha256sum phy-island.exe > SHA256SUMS.txt && cat SHA256SUMS.txt)
