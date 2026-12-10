---
name: systematic-review-protocol
description: >-
  Menyusun/mengaudit protokol tinjauan sistematis (PRISMA-P, PRISMA-S, PRISMA 2020, PRISMA-ScR): PICO, pencarian, penyaringan ganda. Hanya untuk systematic/scoping, bukan naratif. Use when membuat protokol atau menilai kesistematisan tinjauan.
---

# Systematic Review Protocol

## Tujuan

Menghasilkan protokol yang dapat dieksekusi dan diaudit sebelum pencarian dan penyaringan dilakukan, atau mengaudit protokol/tinjauan yang sudah ada terhadap praktik baku.

## Gerbang jenis tinjauan

Tentukan jenis tinjauan sebelum memuat standar apa pun.

- **Systematic review / meta-analysis**: PRISMA-P untuk protokol, PRISMA-S untuk pencarian, PRISMA 2020 untuk laporan akhir dan diagram alur.
- **Scoping review**: PRISMA-ScR (20 item wajib + 2 opsional) dan PRISMA-S untuk pencarian.
- **Rapid review**: belum ada ekstensi PRISMA resmi yang final. Jangan klaim PRISMA.
- **Narrative / literature review biasa**: PRISMA tidak berlaku. Jangan pakai, jangan sebut, jangan buat diagram alur.

Bila pengguna meminta PRISMA untuk tinjauan naratif, jelaskan bahwa PRISMA tidak dirancang untuk itu, lalu tawarkan dua jalan: ubah desain menjadi tinjauan sistematis, atau tetap naratif tanpa klaim PRISMA.

Berkas `references/prisma.md` hanya dibaca dan dipakai bila gerbang di atas lolos untuk systematic atau scoping. Berkas itu memuat pemetaan item PRISMA-P dan PRISMA-S, checklist PRISMA 2020, checklist PRISMA-ScR, skema diagram alur, dan batasan pengisian.

## Langkah

1. **Rumuskan pertanyaan**: gunakan PICO/PECO/SPIDER sesuai desain; tentukan populasi, intervensi/paparan, pembanding, outcome, dan setting.
2. **Tentukan jenis tinjauan**: systematic, scoping, rapid, atau narrative. Terapkan gerbang di atas. Nyatakan jenisnya; jangan menyebut "sistematis" bila tidak ada protokol dan penyaringan ganda.
3. **Kriteria eligibility**: inklusi/eksklusi untuk tahun, bahasa, desain, populasi, dan publikasi (mis. kongres vs jurnal). Catat alasan setiap pengecualian.
4. **Registrasi**: periksa apakah protokol perlu didaftarkan; catat nomor registri bila sudah ada. Untuk PROSPERO, siapkan judul, tim dan kontak, PICO, kriteria eligibility, strategi pencarian, outcome, rencana risiko bias dan sintesis, tanggal mulai, sumber dana, dan konflik kepentingan. PROSPERO ditujukan untuk tinjauan dengan outcome terkait kesehatan; scoping atau topik non-kesehatan biasanya memakai registri lain (mis. OSF). Periksa kriteria registri sebelum mengklaim terdaftar, dan jangan mengarang nomor registri.
5. **Strategi pencarian**: sebutkan database dan platformnya, tanggal pencarian, string boolean persis, controlled vocabulary, filter yang dipakai, dan batas rentang tahun. Bila sistematis atau scoping, lengkapi sesuai item PRISMA-S 1–13 dan gunakan `search-strategy`. Simpan string persisnya.
6. **Penyaringan**: alur identifikasi → duplikat → title/abstract → full text → inklusi. Rencanakan dua penyaring independen, uji kesepakatan (mis. Cohen kappa), prosedur resolusi konflik, dan cara deduplikasi (PRISMA-S 15–16); gunakan `screening`. Untuk tinjauan sistematis, siapkan kerangka diagram alur PRISMA 2020 tanpa angka.
7. **Formulir ekstraksi**: variabel tetap (identitas studi, desain, sampel, pengukuran, intervensi, outcome, unit, angka efek, keterbatasan, halaman/bagian). Uji coba pada 2–3 studi; gunakan `data-extraction`.
8. **Penilaian risiko bias**: rencanakan instrumen yang sesuai; lihat `risk-of-bias-appraisal` bila tersedia. Jangan campur penilaian risiko bias dengan kualitas pelaporan.
9. **Rencana sintesis**: deskriptif bila heterogen; meta-analisis bila efek sebanding (lihat `meta-analysis`); rencanakan subgroup/sensitivitas hanya yang ditetapkan di awal. Untuk tinjauan sistematis, rencanakan penilaian kepastian bukti dengan `grade-certainty`.
10. **Log perubahan**: catat setiap deviasi dari protokol beserta alasan dan tanggal.

## Status checklist pelaporan

Untuk systematic dan scoping, sertakan tabel status per item standar yang berlaku: PRISMA-P dan PRISMA-S untuk systematic, PRISMA-ScR untuk scoping.

- Setiap item diberi status **terpenuhi**, **belum**, atau **N/A**.
- "Terpenuhi" hanya bila isinya benar-benar ada di protokol, bukan karena item sudah disebut.
- "N/A" wajib disertai alasan.
- Checklist adalah rencana, bukan bukti bahwa tinjauan sudah dijalankan.

## Keluaran

- Protokol tertulis dengan bagian bernomor.
- Tabel kriteria inklusi/eksklusi.
- String pencarian per database dan platform, beserta tanggal eksekusi.
- Tabel status checklist PRISMA-P dan PRISMA-S, atau PRISMA-ScR, hanya bila gerbang lolos.
- Kerangka diagram alur PRISMA 2020 tanpa angka (khusus systematic); angka diisi hanya setelah pencarian dan penyaringan dijalankan.
- Formulir ekstraksi kosong yang siap dipakai.
- Daftar deviasi dan keterbatasan yang belum terselesaikan.

## Pembatas

- Jangan memakai PRISMA untuk tinjauan yang bukan sistematis atau scoping, termasuk sebagai hiasan di judul atau lampiran.
- Jangan mengarang jumlah studi, tanggal pencarian, nomor registri, atau hasil penyaringan.
- Jangan mengisi angka diagram alur sebelum ada log nyata; tulis "belum dijalankan", bukan 0 atau perkiraan.
- Jangan mengklaim "sistematis" jika penyaringan ganda dan protokol tidak ada; sebut sebagai tinjauan naratif/scoping.
- Jangan mengubah kriteria inklusi setelah melihat hasil tanpa mencatat deviasi.
- Pisahkan apa yang sudah dilakukan dari apa yang baru direncanakan.
- Jika akses database tidak tersedia, minta eksport metadata dari pengguna dan nyatakan cakupannya.
- Jangan memakai ekstensi PRISMA lain (mis. DTA, IPD, NMA, EcoEvo) tanpa menyebut namanya dan alasannya.

## Skill pendukung

Gunakan sesuai fase. Skill bertanda (S) hanya untuk systematic, (Sc) hanya untuk scoping.

- Pertanyaan dan PICO: `research-question-design`
- Etika dan registrasi: `research-ethics-compliance` (bila melibatkan manusia atau data pribadi)
- Pencarian: `search-strategy` (S, Sc)
- Seleksi studi: `screening` (S, Sc)
- Penyaringan teks penuh: `paper-reading`, `pdf`
- Ekstraksi data: `data-extraction`, `data-validation`
- Risiko bias: `risk-of-bias-appraisal` (S)
- Sintesis kuantitatif: `meta-analysis`, `statistical-analysis` (S)
- Sintesis kualitatif: `qualitative-analysis`
- Kepastian bukti: `grade-certainty` (S)
- Reproducibility: `reproducibility-data-management`
- Batasan: `limitation-analysis`
- Pemetaan dan penelusuran: `literature-mapping`, `deep-research`
- Manajemen referensi: `reference-management`
- Penulisan laporan: `systematic-review-reporting` (S, Sc)

`q1-scopus-paper-review` bukan pengganti penilaian risiko bias dan bukan standar pelaporan tinjauan.
