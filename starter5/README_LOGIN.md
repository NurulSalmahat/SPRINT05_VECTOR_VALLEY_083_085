# README_LOGIN — Vector Valley (Sprint 05)

Panduan singkat alur login, konfigurasi akun uji coba, dan cara menjalankan aplikasi lokal untuk praktikum **Aljabar Linear (25TI2103) — Sprint 05 • Puncak Menara**.

## Akun & Konfigurasi Uji Coba

- **URL Aplikasi:** `http://localhost:43108/`
- **Username Akun Uji (`server/game.db`):** `Nusa123`
- **Password Akun Uji (`server/game.db`):** `NusaSukses`
- **Catatan:** Untuk pengujian bersih Bagian 3, dapat membuat akun lokal baru; untuk pengujian persistensi Bagian 4, gunakan akun yang sama sebelum dan sesudah restart server.

## Alur Login & Persistensi Progres

1. Jalankan server lokal dari folder `server` (`cargo run --locked`).
2. Buka `http://localhost:43108/` di browser.
3. Masukkan username dan password (atau daftar akun lokal baru), lalu masuk ke pelataran.
4. Gerakkan karakter dengan `WASD` atau tombol panah, dekati pintu menara, lalu tekan `E` atau tombol interaksi.
5. Selesaikan panel di dinding utara pada lantai 1 (`L1 · Altar Ortonormal`), lantai 2 (`L2 · Ruang Cermin`), dan lantai 3 (`L3 · Guardian Eigen`), lalu gunakan pintu kanan pada lantai 1 dan 2 setelah terverifikasi.
6. Setelah Guardian kalah dan status menara menampilkan `3/3 tingkat`, ambil tangkapan layar pertama untuk Bagian 4.
7. Hentikan server dengan `Ctrl+C`, jalankan ulang `cargo run --locked` dari `server`, muat ulang halaman, login kembali dengan akun yang sama, masuk ke menara, lalu pastikan progres `3/3 tingkat` tetap tersimpan.

## Cara Menjalankan Program

### 1. Uji Unit Rust (`game_wasm`)
```bash
cd game_wasm
cargo test --locked