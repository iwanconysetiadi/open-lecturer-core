---
name: data-validation
description: Menilai apakah struktur dan nilai data sesuai permintaan analisis serta memberi status validasi yang dapat ditelusuri. Gunakan saat tugas melibatkan data validation.
---

## Standar mutu lintas skill

Gunakan panduan khusus skill ini sebagai prosedur inti dan [standar mutu akademik](references/academic-quality.md) sebagai prinsip lintas tugas. Terapkan hanya langkah yang relevan. Untuk tugas mikro, jawab langsung di chat; buat file bila diminta atau berguna untuk pekerjaan lanjutan. Bedakan apa yang diperiksa/dijalankan dari asumsi atau saran, nyatakan batas yang berpengaruh, dan berhenti untuk meminta input hanya bila kekurangannya mengubah validitas atau arah hasil. Jaga hasil tetap dapat ditinjau manusia.

## Purpose

Membuat quality gate yang eksplisit tanpa mengubah raw data.

## When to use

Setelah data-inspection dan sebelum analisis utama.

## Input requirements

Perlu tujuan analisis, schema/units yang diharapkan, batas domain yang diketahui, dan data inspection.

## Method selection logic

Gunakan aturan validasi eksplisit dari pengguna, dokumentasi alat, atau domain. Pisahkan pengecekan format dari validitas ilmiah; jangan menebak batas valid.

## Workflow

1. Cek format, required columns, types, units, duplicate key, missingness, ranges, labels, time ordering, sampling interval.
2. Catat aturan dan setiap baris/variabel yang gagal/perlu review.
3. Tetapkan status `VALID`, `WARNING`, `REQUIRES REVIEW`, atau `INVALID FOR REQUESTED ANALYSIS` dengan alasan.
4. Tawarkan opsi pemrosesan terpisah tanpa menerapkannya diam-diam.

## Scientific checks

Unit, rentang, dan konsistensi dibandingkan hanya terhadap requirement yang diketahui; unexplained values bukan otomatis error.

## Diagnostics

Tampilkan error/warning counts, lokasi, aturan yang dilanggar, dan konsekuensi analisis.

## Failure conditions

Jangan melanjutkan analisis yang tak dapat ditafsirkan bila schema/unit utama tidak diketahui; minta klarifikasi atau batasi analisis.

## Output contract

`data-validation.md`: rule/status/evidence/impact/recommended action; raw data tetap identik.

## Human checkpoint

Pengguna menyetujui keputusan data cleaning/exclusion/imputation/filtering/normalization.
