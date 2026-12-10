---
name: measurement-uncertainty
description: Menghitung dan membedakan uncertainty pengukuran serta propagasinya dengan asumsi eksplisit. Gunakan saat tugas melibatkan measurement uncertainty.
---

## Standar mutu lintas skill

Gunakan panduan khusus skill ini sebagai prosedur inti dan [standar mutu akademik](references/academic-quality.md) sebagai prinsip lintas tugas. Terapkan hanya langkah yang relevan. Untuk tugas mikro, jawab langsung di chat; buat file bila diminta atau berguna untuk pekerjaan lanjutan. Bedakan apa yang diperiksa/dijalankan dari asumsi atau saran, nyatakan batas yang berpengaruh, dan berhenti untuk meminta input hanya bila kekurangannya mengubah validitas atau arah hasil. Jaga hasil tetap dapat ditinjau manusia.

## Purpose

Menyatakan seberapa terbatas hasil ukur dan perhitungan, bukan memperlakukan uncertainty sebagai error yang sama.

## When to use

Untuk repeated measurements, Type A/Type B, combined/relative/expanded uncertainty, atau propagation.

## Input requirements

Perlu measurand/model, pengukuran dan units, resolusi/sertifikat alat atau sumber Type B, distribusi, jumlah replikasi, covariance/correlation bila relevan, dan coverage factor.

## Method selection logic

Type A dievaluasi dari sebaran pengamatan berulang sesuai measurand; Type B dari informasi alat/kalibrasi/resolusi dan distribusi. Combined uncertainty memakai sensitivities dan covariance bila relevan. Expanded uncertainty memerlukan coverage factor/dasar interpretasi.

## Workflow

1. Definisikan measurand, error source, units, dan model.
2. Pisahkan error, uncertainty, SD, SE, CI, dan tolerance.
3. Hitung Type A/Type B dengan asumsi distribusi dan independence yang dicatat.
4. Propagasikan melalui sensitivitas turunan untuk pendekatan linear; masukkan covariance bila variable berkorelasi.
5. Laporkan combined/relative/expanded uncertainty dengan faktor cakupan dan batas.

## Scientific checks

Dimensi setiap kontribusi cocok; jangan gunakan resolution sebagai uncertainty tanpa model distribusi; jangan mengabaikan covariance bila diketahui/relevan.

## Diagnostics

Tampilkan budget kontribusi, dominan, sensitivitas, pembulatan konsisten, dan uji apakah pendekatan linear masuk akal.

## Failure conditions

Jika spesifikasi alat, distribusi, correlations, atau measurand kurang, berikan formula/field yang diperlukan; jangan menciptakan angka.

## Output contract

`uncertainty.md` dan tabel budget dengan nilai, units, Type/source, distribusi, kontribusi, serta assumptions.

## Human checkpoint

Peneliti/pemilik alat memvalidasi sumber uncertainty, covariance, dan coverage factor.
