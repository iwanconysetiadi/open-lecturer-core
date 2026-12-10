---
name: data-inspection
description: Memeriksa struktur dan pola data tanpa mengubah atau membersihkan data mentah. Gunakan saat tugas melibatkan data inspection.
---

## Standar mutu lintas skill

Gunakan panduan khusus skill ini sebagai prosedur inti dan [standar mutu akademik](references/academic-quality.md) sebagai prinsip lintas tugas. Terapkan hanya langkah yang relevan. Untuk tugas mikro, jawab langsung di chat; buat file bila diminta atau berguna untuk pekerjaan lanjutan. Bedakan apa yang diperiksa/dijalankan dari asumsi atau saran, nyatakan batas yang berpengaruh, dan berhenti untuk meminta input hanya bila kekurangannya mengubah validitas atau arah hasil. Jaga hasil tetap dapat ditinjau manusia.

## Purpose

Memberi ringkasan dataset yang mudah dipahami sebelum analisis.

## When to use

Saat pengguna memberikan CSV/XLSX/TXT tabular, tabel, time-series, calibration, eksperimen, atau simulasi.

## Input requirements

Catat file/sheet, delimiter/encoding bila diketahui, baris header, units, metadata alat, serta tujuan awal. Deteksi tipe/units dari nama kolom hanya sebagai dugaan.

## Method selection logic

Pilih parser yang tersedia untuk format. Prioritaskan CSV; untuk XLSX, cek reader yang terpasang dan tawarkan export ke CSV jika tidak tersedia. Jangan memaksakan format yang dependencynya tidak ada.

## Workflow

1. Baca tanpa menulis ulang raw file; catat dimensi dan nama kolom.
2. Ringkas tipe data, units yang tercantum, jumlah observasi, rentang, label, dan urutan waktu/interval sampling bila relevan.
3. Tandai missing, duplicate, parse errors, impossible/suspicious ranges, dan obvious outliers sebagai observasi.
4. Sajikan **observed issue**, **suggested action**, **impact**, dan **human decision**.

## Scientific checks

Bedakan karakteristik yang dihitung dari batas domain yang diketahui. Jangan menyebut nilai outlier/impossible tanpa aturan domain atau konteks.

## Diagnostics

Tampilkan jumlah/baris yang terdampak dan contoh lokasi, tanpa menyalin data sensitif berlebihan.

## Failure conditions

Berhenti bila file rusak/tidak terbaca, encoding ambigu, atau makna kolom tak cukup untuk validasi domain. Jangan menghapus/mengimputasi/memfilter.

## Output contract

`data-inspection.md`: source, shape, columns/types/units, findings, issues, limitations, dan keputusan yang dibutuhkan.

## Human checkpoint

Pemilik data mengonfirmasi makna kolom, unit, rentang valid, dan aksi cleaning sebelum perubahan.
