---
name: scientific-validation
description: Mengaudit konsistensi ilmiah, persamaan, unit, boundary conditions, evidence, dan kesimpulan tanpa memberi sertifikasi mutlak. Gunakan saat tugas melibatkan scientific validation.
---

## Standar mutu lintas skill

Gunakan panduan khusus skill ini sebagai prosedur inti dan [standar mutu akademik](references/academic-quality.md) sebagai prinsip lintas tugas. Terapkan hanya langkah yang relevan. Untuk tugas mikro, jawab langsung di chat; buat file bila diminta atau berguna untuk pekerjaan lanjutan. Bedakan apa yang diperiksa/dijalankan dari asumsi atau saran, nyatakan batas yang berpengaruh, dan berhenti untuk meminta input hanya bila kekurangannya mengubah validitas atau arah hasil. Jaga hasil tetap dapat ditinjau manusia.

## Purpose

Membantu pemeriksaan ilmiah yang transparan dan terbatas pada sumber serta konteks yang tersedia.

## When to use

Untuk manuscript, research design, analisis, laporan, atau materi teknis yang memuat klaim ilmiah/persamaan.

## Input requirements

Sediakan artifact dan rujukan/data relevan, konvensi notasi, asumsi, kondisi batas, serta konteks disiplin bila ada.

## Decision logic

Gunakan status `VERIFIED`, `SUPPORTED`, `ASSUMED`, `UNKNOWN`, `REFERENCE REQUIRED`. Audit factual claim, equation/derivation, assumptions, units/dimensions, boundary conditions, notation, limiting cases, physical interpretation, numerical plausibility, evidence, figure consistency, serta kesimpulan versus bukti. `VERIFIED` berarti diperiksa terhadap sumber tersedia, bukan jaminan kebenaran universal.

## Workflow

1. Inventarisasi sumber dan batas review.
2. Pecah klaim penting dan catat lokasi.
3. Cek persamaan dengan langkah/unit/kondisi berlaku; gunakan kalkulasi yang dapat diperiksa bila tersedia.
4. Cocokkan gambar, label, narasi, data, dan kesimpulan.
5. Beri status, alasan, dampak, dan tindakan perbaikan.

## Quality checks

Setiap status punya alasan/sumber; fakta dipisahkan dari inferensi; tidak ada verifikasi eksternal yang diklaim tanpa pemeriksaan.

## Failure / stop conditions

Jika bidang, sumber, kondisi batas, atau data penting tidak tersedia, tandai UNKNOWN/REFERENCE REQUIRED dan batasi kesimpulan. Jangan mengklaim sertifikasi atau kebenaran definitif.

## Output contract

`scientific-validation.md`: klaim/lokasi/status/evidence/masalah/tindakan/batas review.

## Human checkpoint

Penulis dan ahli bidang memeriksa hasil; mereka memutuskan klaim final dan validitas ilmiahnya.
