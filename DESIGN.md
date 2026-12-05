# DESIGN.md — InforkesRust (M13)

Arah: aplikasi pengolahan data kesehatan Kelompok 1 harus terasa tenang,
rapi, dan bisa dipakai saat demo di kelas. Data yang diprioritaskan, bukan
hiasan.

## Token
- Aksen: teal `#0F766E` (tombol utama, tab aktif, angka yang sudah bersih).
- Navy: `#1F3864` (banner judul saja).
- Latar: putih `#FFFFFF`; panel abu `#F1F5F9`; garis `#E2E8F0`.
- Teks: `#0F172A`; teks sekunder `#475569`; sub banner `#CBD5E1`.
- Satu radius: `10px` di semua kartu, tombol, input, dan banner.
- Satu keluarga font: tumpukan font sistem (`system-ui, -apple-system,
  "Segoe UI", sans-serif`). Tidak memakai Inter atau font unduhan lain.
- Satu set ikon: SVG sebaris, satu gaya garis tipis. Nol emoji sebagai ikon.

## Aturan
- Tanpa gradien, tanpa glow, tanpa efek kaca.
- Tanpa kartu di dalam kartu; metrik memakai kartu putih berbingkai.
- Satu bagian per layar; hierarki jelas; jarak antar bagian 16–24px.
- Semua state dirancang: kosong (belum ada data), memuat, galat, sukses.
- Target sentuh minimal 44px; fokus keyboard terlihat (outline navy).
- Tabel dibungkus kontainer scroll horizontal; tidak ada overflow halaman.
- Bahasa antarmuka: Indonesia.
