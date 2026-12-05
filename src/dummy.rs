//! Pembuat data dummy M13: salinan data bersih yang disuntik 5 jenis
//! kesalahan sengaja, sama seperti `buat_dummy` di app.py Python.
//! RNG deterministik (SplitMix64) supaya hasil bisa diulang dengan seed.

use crate::logic::{Baris, KOLOM};

pub const SINGKATAN_PROVINSI: [(&str, &str); 10] = [
    ("Jawa Barat", "Jabar"),
    ("Jawa Timur", "Jatim"),
    ("Jawa Tengah", "Jateng"),
    ("Kalimantan Barat", "Kalbar"),
    ("Kalimantan Timur", "Kaltim"),
    ("Sulawesi Selatan", "Sulsel"),
    ("Sumatera Utara", "Sumut"),
    ("Nusa Tenggara Timur", "NTT"),
    ("Nusa Tenggara Barat", "NTB"),
    ("DI Yogyakarta", "Jogja"),
];

pub const TEKS_TIPE: [&str; 6] = [
    "dua puluh lima",
    "1.200",
    "tiga puluh",
    "45 orang",
    "seratus",
    "lima belas",
];

pub const NEGATIF: [i64; 5] = [-5, -12, -3, -20, -8];

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_add(0x9E3779B97F4A7C15))
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }

    pub fn di_bawah(&mut self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        (self.next_u64() % n as u64) as usize
    }

    pub fn acak(&mut self, data: &mut [usize]) {
        for i in (1..data.len()).rev() {
            let j = self.di_bawah(i + 1);
            data.swap(i, j);
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PermintaanDummy {
    pub missing: usize,
    pub duplikat: usize,
    pub format: usize,
    pub tipe: usize,
    pub invalid: usize,
    pub seed: u64,
}

impl Default for PermintaanDummy {
    fn default() -> Self {
        Self {
            missing: 8,
            duplikat: 6,
            format: 8,
            tipe: 5,
            invalid: 4,
            seed: 42,
        }
    }
}

/// Hasil: (baris dummy, dokumentasi kesalahan).
pub fn buat_dummy(asli: &[Baris], minta: PermintaanDummy) -> (Vec<Baris>, Vec<String>) {
    let mut rng = Rng::new(minta.seed);
    let mut dummy: Vec<Baris> = asli.to_vec();
    let mut doc: Vec<String> = Vec::new();

    let mut indeks: Vec<usize> = (0..dummy.len()).collect();
    rng.acak(&mut indeks);
    let mut pakai: Vec<usize> = Vec::new();
    let ambil = |n: usize, indeks: &[usize], pakai: &mut Vec<usize>| -> Vec<usize> {
        let mut hasil = Vec::new();
        for &i in indeks {
            if !pakai.contains(&i) {
                hasil.push(i);
                pakai.push(i);
                if hasil.len() == n {
                    break;
                }
            }
        }
        hasil
    };

    for i in ambil(minta.missing, &indeks, &mut pakai) {
        dummy[i].jumlah = String::new();
        doc.push(format!(
            "Baris {} di file CSV (data ke-{}): Missing value, kolom Jumlah dikosongkan.",
            i + 2,
            i + 1
        ));
    }

    for i in ambil(minta.format, &indeks, &mut pakai) {
        let nilai = dummy[i].provinsi.clone();
        let pilihan = rng.di_bawah(3);
        let baru = match pilihan {
            0 => nilai.to_uppercase(),
            1 => nilai.to_lowercase(),
            _ => SINGKATAN_PROVINSI
                .iter()
                .find(|(k, _)| *k == nilai)
                .map(|(_, v)| v.to_string())
                .unwrap_or_else(|| nilai.to_uppercase()),
        };
        dummy[i].provinsi = baru.clone();
        doc.push(format!(
            "Baris {} di file CSV (data ke-{}): Format tidak konsisten, kolom Provinsi diubah jadi '{baru}'.",
            i + 2,
            i + 1
        ));
    }

    for i in ambil(minta.tipe, &indeks, &mut pakai) {
        // "1.200" lolos sebagai angka (1.2) di Rust maupun di Python
        // (pandas to_numeric juga menghasilkan 1.2), jadi bukan kesalahan
        // tipe. Hanya pilih teks yang benar-benar tidak bisa jadi angka,
        // supaya jumlah kesalahan tipe yang diminta selalu tercapai.
        let kandidat: Vec<&str> = TEKS_TIPE
            .iter()
            .copied()
            .filter(|t| crate::logic::parse_angka(t).is_none())
            .collect();
        let teks = kandidat[rng.di_bawah(kandidat.len())];
        dummy[i].jumlah = teks.to_string();
        doc.push(format!(
            "Baris {} di file CSV (data ke-{}): Tipe data tidak sesuai, kolom Jumlah diubah jadi teks '{teks}'.",
            i + 2,
            i + 1
        ));
    }

    for i in ambil(minta.invalid, &indeks, &mut pakai) {
        let nilai = NEGATIF[rng.di_bawah(NEGATIF.len())];
        dummy[i].jumlah = nilai.to_string();
        doc.push(format!(
            "Baris {} di file CSV (data ke-{}): Nilai tidak valid, kolom Jumlah diubah jadi {nilai} (negatif).",
            i + 2,
            i + 1
        ));
    }

    let duplikat_idx = ambil(minta.duplikat, &indeks, &mut pakai);
    let mut tambahan: Vec<Baris> = Vec::new();
    for &i in &duplikat_idx {
        tambahan.push(dummy[i].clone());
        doc.push(format!(
            "Baris {} di file CSV (data ke-{}): Data duplikat, baris ini digandakan di akhir file.",
            i + 2,
            i + 1
        ));
    }
    dummy.extend(tambahan);

    let _ = KOLOM;
    (dummy, doc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::{baca_csv, periksa_data};

    const ASLI: &str = include_str!("../data/data_asli_kelompok1.csv");

    #[test]
    fn dummy_buatan_mempunyai_jumlah_kesalahan_yang_diminta() {
        let asli = baca_csv(ASLI).unwrap();
        let (dummy, doc) = buat_dummy(&asli, PermintaanDummy::default());
        assert_eq!(dummy.len(), 348);
        assert_eq!(doc.len(), 31);
        let lap = periksa_data(&dummy);
        assert_eq!(lap.missing_total, 8);
        assert_eq!(lap.duplikat, 6);
        assert_eq!(lap.invalid_total, 4);
        assert_eq!(lap.tipe_total, 5);
        // Format: singkatan (mis. Jabar) tidak membentuk grup dengan bentuk
        // aslinya, persis seperti logika Python, jadi jumlah grup format
        // bisa kurang dari 8 tergantung hasil acak. Yang penting tidak lebih.
        assert!(lap.format_total <= 8);
    }

    #[test]
    fn dummy_dengan_seed_sama_hasilnya_sama() {
        let asli = baca_csv(ASLI).unwrap();
        let (a, _) = buat_dummy(&asli, PermintaanDummy::default());
        let (b, _) = buat_dummy(&asli, PermintaanDummy::default());
        assert_eq!(a, b);
    }
}
