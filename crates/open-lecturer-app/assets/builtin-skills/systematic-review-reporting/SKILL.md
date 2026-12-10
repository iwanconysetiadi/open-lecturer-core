---
name: systematic-review-reporting
description: >-
  Menulis laporan tinjauan sistematis sesuai PRISMA 2020: kerangka 27 item, abstrak 12 item, diagram alur, tabel karakteristik studi, risiko bias, dan summary of findings. Use when menyusun atau memeriksa laporan review sistematis.
---

# Systematic Review Reporting

## Tujuan

Menghasilkan laporan tinjauan sistematis yang strukturnya sesuai PRISMA 2020 dan
setiap angkanya dapat ditelusuri ke log pencarian, tabel ekstraksi, penilaian
risiko bias, atau hasil sintesis.

## Kapan dipakai

- Menulis atau memeriksa laporan tinjauan sistematis.
- Scoping review memakai PRISMA-ScR, bukan kerangka 27 item ini.
- Tinjauan naratif tidak memakai PRISMA. Nyatakan jenisnya dan jangan meminjam
  istilah PRISMA untuk naskah naratif.

Bila protokol belum ada, berhenti dan gunakan `systematic-review-protocol`
terlebih dahulu. Laporan tidak boleh lebih lengkap daripada bukti yang ada.

## Langkah

1. **Kunci sumber angka**: log pencarian, log penyaringan, tabel ekstraksi,
   penilaian risiko bias, dan hasil sintesis. Jangan mengambil angka dari draf,
   abstrak, atau ingatan.
2. **Susun kerangka 27 item** menjadi bagian naskah. Tandai item yang wajib
   memuat angka: seleksi studi, karakteristik, risiko bias, hasil, sintesis,
   bias pelaporan, kepastian bukti.
3. **Tulis abstrak terstruktur** mengikuti 12 item: latar, tujuan, metode
   (sumber, kriteria, risiko bias, sintesis), hasil (jumlah studi dan peserta,
   efek dengan CI, heterogenitas), kepastian bukti, kesimpulan, registrasi.
4. **Metode**: sebut protokol dan nomor registrasi, daftar deviasi beserta
   alasannya, string pencarian persis per database dan tanggalnya, proses
   seleksi (jumlah penilai, kappa), proses ekstraksi, instrumen risiko bias,
   dan metode sintesis.
5. **Hasil**: seleksi studi, karakteristik studi, risiko bias per studi, hasil
   tiap studi, hasil sintesis, bias pelaporan, dan kepastian bukti. Setiap
   subbagian merujuk tabel atau gambar yang sesuai.
6. **Diskusi**: tafsir, keterbatasan bukti, keterbatasan tinjauan, dan implikasi.
   Jangan mengulang angka yang sudah ada di hasil tanpa menambah tafsir.
7. **Informasi lain**: registrasi dan protokol, dukungan, konflik kepentingan,
   ketersediaan data, kode, dan materi lain.

## Tabel dan gambar

Tabel dan gambar adalah bukti, bukan hiasan. Setiap sel dan setiap batang harus
berasal dari catatan yang dapat ditunjuk.

Plot dibuat oleh alur plotting (dalam tim: asisten plotting), bukan oleh
penulis. Tugas penulis adalah memastikan angka pada keterangan cocok dengan
hasil analisis, menyebut berkas sumbernya, dan merujuk gambar itu di teks.

### Tabel yang wajib ada

| Tabel | Kolom minimum |
| --- | --- |
| Karakteristik studi | ID studi, desain, setting, populasi dan n, intervensi/paparan, pembanding, outcome, waktu, catatan |
| Risiko bias | ID studi × domain instrumen, judgement, locator bukti |
| Summary of findings | Outcome, efek + CI, jumlah studi dan peserta, level kepastian, komentar |
| Studi dikecualikan | ID, alasan eksklusi per kategori (boleh di lampiran) |
| String pencarian | Database, platform, tanggal, string persis, jumlah record (lampiran) |

Aturan tabel:

- Angka total harus konsisten dengan teks dan dengan diagram alur.
- Tabel dibuat dari tabel ekstraksi, bukan diketik ulang dari narasi.
- Sel kosong ditulis "NR" atau "tidak dilaporkan", bukan dibiarkan kosong.
- Satuan dan arah skor dicantumkan di kepala kolom atau catatan kaki.

### Gambar

- **Diagram alur PRISMA** adalah gambar utama. Angkanya berasal dari log
  penyaringan. Setiap tahap yang belum dijalankan ditulis "belum dijalankan",
  bukan 0.
- **Forest plot** dibuat dari hasil analisis, bukan digambar ulang dengan tangan.
  Keterangan memuat model, ukuran efek, CI, jumlah studi, dan I²/τ².
- **Funnel plot** hanya bila jumlah studi memadai (umumnya ≥10). Bila kurang,
  nyatakan bahwa asesmen bias publikasi tidak dapat dilakukan.
- **Gambar risiko bias** (mis. traffic light) dibuat dari tabel risiko bias,
  bukan dari kesan umum.

Aturan gambar:

- Setiap gambar bernomor, punya keterangan, dan dirujuk di teks.
- Simpan berkas gambar beserta skrip atau data yang menghasilkannya.
- Jangan memakai tangkapan layar perangkat lunak sebagai pengganti hasil yang
  dapat direproduksi, kecuali memang itu keluarannya dan diberi keterangan.
- Jangan membuat gambar yang tidak didukung data; lebih baik menyatakan tidak ada.

## Keluaran

- Draf naskah dengan bagian sesuai 27 item.
- Abstrak terstruktur 12 item.
- Diagram alur dengan angka dari log.
- Tabel karakteristik, risiko bias, summary of findings, dan lampiran pencarian.
- Daftar item yang belum dapat diisi beserta alasannya.
- Daftar deviasi protokol dan keterbatasan.

## Pembatas

- Jangan mengarang angka, CI, jumlah studi, atau jumlah peserta.
- Jangan menyalin angka ke tabel sintesis tanpa pernah mengekstraknya.
- Jangan menyebut "sesuai PRISMA" hanya karena urutan bagiannya mirip.
- Jangan membuat forest atau funnel plot dari data yang tidak diekstrak.
- Jangan menggambar plot sendiri bila alur plotting tersedia; serahkan kepada
  asisten plotting, lalu integrasikan hasilnya dengan keterangan yang benar.
- Jangan menampilkan funnel plot untuk jumlah studi kecil tanpa catatan.
- Jangan menyesuaikan keterangan gambar agar cocok dengan angka; perbaiki
  angkanya atau tarik gambarnya.
- Jangan menghapus item yang tidak terpenuhi; tandai dan jelaskan.

## Skill pendukung

`systematic-review-protocol`, `data-extraction`, `risk-of-bias-appraisal`,
`meta-analysis`, `grade-certainty`, `scientific-plotting`, `document-export`,
`officecli-academic-paper`, `claim-evidence-alignment`,
`reproducibility-data-management`.
