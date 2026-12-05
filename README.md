# InforkesRust — Aplikasi Pengolahan Data Kesehatan (Minggu 13)

Aplikasi pengolahan data kesehatan Kelompok 1, mata kuliah Informatika
Kesehatan (AK045238, Bu Emellika Rahmayana, kelas 2IA13 Gunadarma).
Dibangun ulang dari aplikasi Streamlit Python Kelompok 1 ke Rust (Axum +
Tokio) sebagai satu binary, tanpa runtime Python di server.

Anggota Kelompok 1: Musa Abdul Jabbar, Muhammad Lintar, Rio Derry, Nabil,
Faiz, Zakia.

Tema data (3 jenis SDM dari portal SATUSEHAT Data): Tenaga Ahli Teknologi
Laboratorium Medik, Tenaga Psikologi Klinis, Tenaga Keterapian Fisik.

Kolom dataset: Provinsi, Jenis Fasilitas Kesehatan, Jenis SDM, Jumlah.

## Fitur (Minggu 13 saja)

1. Unggah dataset CSV, atau muat data contoh (data asli bersih / data dummy).
2. Tampilkan data yang dimasukkan sebagai tabel.
3. Pemeriksaan kualitas data: nilai kosong, baris duplikat, format tidak
   konsisten (nama provinsi), tipe data tidak sesuai (Jumlah berisi teks),
   nilai tidak valid (Jumlah negatif).
4. Pembersihan satu klik: hapus duplikat, seragamkan format teks
   (singkatan DI / DKI / NTT dipertahankan), ubah teks jadi angka (gagal
   jadi kosong), negatif jadi kosong, lalu tangani nilai kosong dengan
   tiga strategi: hapus baris, isi 0, atau isi median / modus.
   Menampilkan sebelum dan sesudah, log perubahan, dan data hasil bersih.
5. Unduh dataset hasil pembersihan (CSV).
6. Tab Buat Data Dummy: buat data dummy dari data asli dengan 5 jenis
   kesalahan sengaja (missing, duplikat, format, tipe, nilai tidak valid),
   lengkap dengan dokumentasi kesalahannya.

Dashboard Power BI Minggu 14 adalah langkah berikutnya dan belum ada di
repo ini.

## Logika: sama dengan aplikasi Python

Fungsi `periksa_data`, `bersihkan_data`, dan `rapikan_teks` di `src/logic.rs`
mereplikasi 1:1 logika `app.py` di aplikasi Streamlit Kelompok 1, termasuk
aturan normalisasi provinsi dan urutan langkah pembersihan. Satu-satunya
penyimpangan yang diketahui dan didokumentasikan di `src/logic.rs`:
duplikat dihitung dari kesamaan keempat kolom sebagai teks mentah (di
Python, `duplicated()` menganggap NaN sama dengan NaN). Pada data dummy,
keenam baris duplikat adalah salinan baris bersih tanpa nilai kosong,
jadi hasilnya sama: 6.

Hasil yang terverifikasi (tes otomatis dan curl):

- Data dummy (348 baris): 31 kesalahan — missing 8, duplikat 6, format 8,
  tipe 5, invalid 4.
- Setelah dibersihkan (strategi hapus baris): 325 baris, semua pemeriksaan 0.
- Data asli (342 baris): 0 kesalahan.

## Cara jalan lokal

```sh
cargo run
# buka http://127.0.0.1:8502
```

Port bisa diubah dengan variabel lingkungan `PORT`:

```sh
PORT=8080 cargo run
```

Tambah `?contoh=dummy` atau `?contoh=asli` di alamat untuk langsung
memuat data contoh saat halaman dibuka.

## Tes

```sh
cargo test
cargo clippy --all-targets
cargo fmt --check
```

## Cara jalan di VPS 1

Binary release di-build di VM lalu disalin ke VPS 1 dan dijalankan sebagai
systemd service `inforkesrust` (port 8502):

```sh
cargo build --release
# salin target/release/inforkesrust ke VPS 1 (jalur Tailscale, user agentuser):
#   /home/agentuser/inforkesrust/inforkesrust
```

Isi service (`/etc/systemd/system/inforkesrust.service` di VPS 1, perlu
sudo di VPS):

```ini
[Unit]
Description=Aplikasi Pengolahan Data Kesehatan Inforkes Kelompok 1 (Rust)
After=network.target

[Service]
User=agentuser
WorkingDirectory=/home/agentuser/inforkesrust
ExecStart=/home/agentuser/inforkesrust/inforkesrust
Environment=PORT=8502
Restart=always
RestartSec=5

[Install]
WantedBy=multi-user.target
```

Lalu:

```sh
sudo systemctl daemon-reload
sudo systemctl enable --now inforkesrust
sudo systemctl status inforkesrust
curl http://<IP-Tailscale-VPS-1>:8502/health
```

Aplikasi dibuka dari perangkat yang sudah masuk Tailscale:
`http://<IP-Tailscale-VPS-1>:8502/`

## Akses publik (tanpa Tailscale, untuk demo di kelas)

Aplikasi ini juga dibuka ke internet publik lewat Cloudflare Quick
Tunnel (cloudflared, sudah terpasang di VPS 1). Tidak ada port firewall
yang dibuka; VPS 1 berada di balik NAT sehingga akses langsung ke port
8502 dari internet publik tidak bisa.

Tunnel dijalankan sebagai user systemd service
`inforkesrust-tunnel` di VPS 1 (user agentuser, `Restart=always`,
otomatis jalan lagi saat reboot), isinya:

```ini
[Service]
ExecStart=/home/agentuser/.local/bin/cloudflared tunnel --url http://127.0.0.1:8502
StandardOutput=append:/home/agentuser/inforkesrust-tunnel.log
StandardError=append:/home/agentuser/inforkesrust-tunnel.log
```

URL publiknya acak (`https://<nama-acak>.trycloudflare.com`) dan
**berubah setiap kali service tunnel di-restart**. Jangan jadikan URL
itu sebagai alamat permanen di dokumen atau slide. Ambil URL yang
sedang aktif dari log tunnel di VPS 1:

```sh
# di VPS 1 (user agentuser):
grep -o 'https://[a-z0-9-]*\.trycloudflare\.com' ~/inforkesrust-tunnel.log | sort -u
systemctl --user status inforkesrust-tunnel --no-pager
```

Cek service dan ambil ulang URL sebelum demo di kelas. Kalau service
tunnel mati, nyalakan lagi dengan
`systemctl --user enable --now inforkesrust-tunnel`, lalu ambil URL
barunya dari log seperti di atas.

Akses Tailscale tetap jalan berdampingan dengan tunnel publik ini
(port dan service aplikasi tidak berubah).

Untuk URL publik yang tetap (tidak berubah saat restart), perlu Named
Tunnel Cloudflare + domain sendiri — itu butuh akun Cloudflare dan
domain, dan belum disiapkan di sini.

## Endpoint API

- `GET /` — halaman aplikasi
- `GET /health` — `{"status": "ok"}`
- `GET /api/contoh/asli` dan `GET /api/contoh/dummy` — unduh CSV contoh
- `POST /api/periksa-csv` — body CSV mentah, balasan JSON laporan + baris
- `POST /api/periksa` — multipart field `file`
- `POST /api/bersihkan-csv?strategi=hapus|nol|median` — body CSV mentah
- `POST /api/bersihkan` — multipart field `file` + field `strategi`
- `GET /api/bersihkan-contoh?contoh=dummy&strategi=hapus` — unduh CSV bersih
- `POST /api/dummy` — JSON `{missing, duplikat, format, tipe, invalid, seed}`,
  balasan JSON baris dummy + dokumentasi + CSV + laporan

## Desain

Lihat `DESIGN.md`: satu aksen teal `#0F766E`, banner navy `#1F3864`,
satu radius `10px`, tanpa gradien/glow/kaca, ikon SVG sebaris, nol emoji
sebagai ikon.

## Data contoh

`data/data_asli_kelompok1.csv` (342 baris bersih) dan
`data/data_dummy_kelompok1.csv` (348 baris, 31 kesalahan sengaja) adalah
data contoh Kelompok 1 (struktur tiruan SATUSEHAT). `data/dokumentasi_dummy.txt`
mendokumentasikan tiap kesalahan yang disuntikkan ke data dummy.
