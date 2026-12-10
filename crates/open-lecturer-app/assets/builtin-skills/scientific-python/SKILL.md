---
name: scientific-python
description: Membuat script komputasi saintifik yang dapat dijalankan ulang dan tidak mengubah data mentah. Gunakan saat tugas melibatkan scientific python.
---

## Standar mutu lintas skill

Gunakan panduan khusus skill ini sebagai prosedur inti dan [standar mutu akademik](references/academic-quality.md) sebagai prinsip lintas tugas. Terapkan hanya langkah yang relevan. Untuk tugas mikro, jawab langsung di chat; buat file bila diminta atau berguna untuk pekerjaan lanjutan. Bedakan apa yang diperiksa/dijalankan dari asumsi atau saran, nyatakan batas yang berpengaruh, dan berhenti untuk meminta input hanya bila kekurangannya mengubah validitas atau arah hasil. Jaga hasil tetap dapat ditinjau manusia.

## Purpose

Mengubah workflow analisis yang disetujui menjadi script yang jelas bagi peneliti dan dapat diulang.

## When to use

Saat menghasilkan analisis, fitting, uncertainty, plot, atau pemodelan yang mendapat manfaat dari script.

## Input requirements

Perlu input path/schema, tujuan, metode yang disetujui, units, output contract, dependency yang tersedia, dan konfigurasi/random seed bila stochastic.

## Method selection logic

Gunakan pustaka yang sudah tersedia: NumPy, SciPy, pandas, Matplotlib bila cocok. Cek availability/versi sebelum memilih; jangan memasang paket otomatis. XLSX reader opsional; bila tidak tersedia, minta CSV. Gunakan standard library untuk kebutuhan sederhana bila memadai.

## Workflow

1. Pisahkan loading, validation, processing, analysis, diagnostics, tables, dan plotting.
2. Taruh konfigurasi bernama di satu tempat; hindari magic numbers.
3. Pertahankan raw input read-only; output ke lokasi terpisah dan deterministik.
4. Catat script, method, units, dependencies, assumptions, and outputs.
5. Jalankan script hanya setelah metode/transformasi disetujui; catat error secara terbaca.

## Scientific checks

Tidak ada state chat tersembunyi; seed bila stochastic; path dan units jelas; missing/outlier treatment dicatat; outputs traceable.

## Diagnostics

Catat jumlah input/output baris, versi paket, method/config, checks, warnings, dan hasil yang dibentuk.

## Failure conditions

Hentikan bila dependency/input/method tak tersedia. Jangan menginstal paket, menimpa raw data, atau mengklaim hasil tanpa execution.

## Output contract

`analysis.py`/script relevan dan README instruksi; output tabel/grafik/metadata ditulis terpisah dari raw data.

## Human checkpoint

Manusia menyetujui cleaning, filtering, assumptions, dan inferential method sebelum compute.
