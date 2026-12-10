---
name: reproducibility-data-management
description: >-
  Menyusun data management plan (DMP) dan praktik keterulangan: FAIR, praregistrasi, versi data/kode, izin dan repositori (OSF/Zenodo), de-identifikasi, serta data/code availability statement. Use when diminta membuat DMP proposal, menyiapkan repositori dan availability statement, atau mengaudit apakah analisis dapat diulang oleh pihak lain tanpa mengubah data mentah.
---

# Reproducibility & Data Management

## Tujuan

Membuat data dan kode dapat ditemukan, diakses, digunakan ulang, dan dapat dilacak, sambil melindungi data sensitif dan menjaga data mentah tetap utuh.

## Langkah

1. **Inventarisasi data**: jenis (mentah, olahan, turunan), format, volume, unit, pemilik, dan siapa yang boleh mengakses. Tandai data sensitif.
2. **DMP**: tulis tujuan, legalitas, etika, storage, backup, retensi, destruksi, dan tanggung jawab. Sesuaikan dengan kebijakan funder/institusi (lihat `grant-proposal-design` bila relevan).
3. **FAIR**: temukan (DOI/metadata), akses (protokol dan izin), interoperabilitas (format baku, controlled vocabulary), penggunaan ulang (lisensi jelas).
4. **Praregistrasi**: daftarkan hipotesis, desain, dan rencana analisis di registri (mis. OSF) sebelum hasil tersedia. Jangan mengarang tanggal praregistrasi.
5. **Versi & jejak kerja**: gunakan Git untuk kode, nomor versi untuk dataset, catat perubahan, dan simpan checksum. Jangan menimpa data mentah; hasilkan turunan baru.
6. **Lingkungan komputasi**: catat versi library/OS atau gunakan container; sertakan skrip entry point yang dapat dijalankan ulang (lihat `scientific-python`).
7. **De-identifikasi & keamanan**: hapus identifier langsung, kontrol akses, enkripsi, dan pisahkan kunci pemetaan bila diperlukan. Jangan mempublikasikan data yang dapat mengidentifikasi subjek.
8. **Repositori & availability statement**: pilih repositori (OSF, Zenodo, institusional), tentukan embargo, dan tulis pernyataan di naskah dengan DOI/tautan bila sudah ada. Bedakan "tersedia pada penulis" dari "tersedia publik".
9. **Audit keterulangan**: cek apakah orang lain dapat mereproduksi langkah utama hanya dari artefak yang dibagikan.

## Keluaran

- Dokumen DMP.
- Daftar inventaris data dengan status sensitivitas.
- Struktur repositori dan konvensi penamaan.
- Skrip + environment lock/checksum.
- Data/code availability statement yang siap dipakai.

## Pembatas

- Jangan mengklaim data "publik tersedia" sebelum benar-benar diunggah.
- Jangan membocorkan data sensitif demi keterulangan.
- Jangan mengubah data mentah; simpan turunan.
- Jangan mengarang DOI, tanggal registrasi, atau lisensi.
- Jika repositori belum tersedia, tulis status "direncanakan".

## Skill pendukung

`statistical-analysis`, `scientific-python`, `data-inspection`, `data-validation`, `research-ethics-compliance`, `academic-integrity-check`, `methodology-design`.
