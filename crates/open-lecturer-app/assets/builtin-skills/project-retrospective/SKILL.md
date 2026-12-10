---
name: project-retrospective
description: Mengubah pengalaman satu run menjadi pelajaran yang dapat diuji, lalu mempromosikan hanya pelajaran terverifikasi menjadi skill atau aturan. Gunakan saat tugas melibatkan project retrospective.
---

## Tujuan

Skill ini menutup jarak antara "sudah pernah gagal" dan "tidak akan gagal dengan cara yang sama". Tanpa prosedur ini, setiap sesi baru mengulang kesalahan yang sama karena transkrip lama tidak pernah dibaca ulang.

Prinsipnya: pengalaman bukan pelajaran sampai ditulis, diberi bukti, dan diuji.

## Kapan dipakai

- Run panjang selesai: satu bab, satu naskah, satu deck, satu tim.
- Gate yang sama gagal lebih dari sekali.
- Sebelum memulai pekerjaan lanjutan pada proyek yang pernah dikerjakan.
- Saat pengguna meminta peningkatan mutu berulang pada jenis keluaran yang sama.

Untuk pekerjaan buku, paper, slide, laporan riset, analisis, dan produksi dokumen akademik, baca juga [pelajaran lintas proyek](ACADEMIC-PRODUCTION.md) sebelum mulai. Pelajaran ini berasal dari beberapa siklus produksi dan QA nyata; gunakan aturan yang relevan, bukan seluruh checklist tanpa memilih.

## Berkas proyek

| Berkas | Isi |
|---|---|
| `docs/retros/lessons.md` | indeks pelajaran bernomor untuk proyek ini |
| `docs/retros/regression.md` | kasus uji yang harus tetap lolos setelah skill diubah |

Buat `regression.md` hanya bila kasusnya lebih dari sepuluh; selebihnya letakkan bagian "Kasus regresi" di akhir `lessons.md`.

## Format entri

```markdown
### L-012 — Judul singkat dan spesifik
- **Gejala**: apa yang terlihat salah, terukur bila mungkin.
- **Akar**: mengapa terjadi, bukan siapa yang salah.
- **Aturan**: tindakan konkret yang mencegah pengulangan.
- **Bukti**: `path:baris` atau nama artifact.
- **Cakupan**: proyek ini | semua proyek
- **Status**: diajukan | disetujui | ditolak | diuji
```

Aturan harus berupa perintah yang bisa dijalankan, bukan imbauan. "Periksa konsistensi notasi" bukan aturan; "setiap simbol baru dicatat di `docs/notation-ledger.md` sebelum dipakai di bab" adalah aturan.

## Prosedur

1. **Kumpulkan bukti.** Baca log kegagalan, laporan gate, diff, dan artifact. Jangan mengandalkan ingatan atau ringkasan.
2. **Pilih tiga sampai tujuh pelajaran.** Pelajaran yang tidak dapat ditunjukkan buktinya bukan pelajaran; hapus.
3. **Tulis entri.** Satu entri satu akar masalah. Bila satu kegagalan punya dua akar, buat dua entri.
4. **Tentukan cakupan.** `proyek ini` bila aturan bergantung pada data, template, atau keputusan khusus proyek. `semua proyek` hanya bila kegagalan terbukti berulang di lebih dari satu proyek.
5. **Promosikan dengan persetujuan.** Hanya entri `semua proyek` dan `disetujui` yang boleh masuk ke file skill atau aturan. Instruksi eksplisit pengguna untuk mempromosikan temuan menjadi skill/aturan adalah persetujuan; permintaan untuk menyelidiki saja bukan persetujuan.
6. **Uji ulang.** Setiap perubahan skill diuji terhadap "Kasus regresi". Bila kasus lama kembali gagal, batalkan perubahan.

## Batas yang harus dijaga

- **Jangan mempromosikan satu insiden.** Satu kegagalan bisa kebetulan. Cari kemunculan kedua sebelum menyimpulkan pola.
- **Jangan menyalin ulang isi skill.** Bila aturan sudah ada di skill lain, entri cukup menunjuk skill itu; duplikasi membuat instruksi saling bertentangan.
- **Jangan mencatat fakta proyek sebagai aturan umum.** Path, nama jurnal, dan nomor versi adalah konteks, bukan kaidah.
- **Jangan mencatat pujian.** "Hasil bagus" tanpa mekanisme tidak dapat diulang dan tidak layak masuk indeks.
- **Jangan menumpuk aturan tanpa batas.** Bila skill melewati sekitar 120 baris, gabungkan atau hapus aturan yang sudah tercakup.

## Saat memulai pekerjaan lanjutan

1. Baca `docs/retros/lessons.md` bila ada.
2. Untuk produksi akademik, baca `ACADEMIC-PRODUCTION.md`.
3. Terapkan entri berstatus `disetujui` atau `diuji` yang cakupannya relevan.
4. Jangan menerapkan entri `ditolak`; alasan penolakan disimpan agar tidak diajukan ulang.

## Saat menyelesaikan pekerjaan

1. Periksa apakah ada kegagalan baru, pengulangan, atau koreksi pengguna yang berulang.
2. Tambahkan entri hanya bila ada bukti.
3. Laporkan jumlah entri baru dan entri yang menunggu persetujuan. Jangan mengubah skill sendiri.
