---
name: numerical-modeling
description: Membantu komputasi numerik dasar dengan metode, error, convergence, stability, dan benchmark eksplisit. Gunakan saat tugas melibatkan numerical modeling.
---

## Standar mutu lintas skill

Gunakan panduan khusus skill ini sebagai prosedur inti dan [standar mutu akademik](references/academic-quality.md) sebagai prinsip lintas tugas. Terapkan hanya langkah yang relevan. Untuk tugas mikro, jawab langsung di chat; buat file bila diminta atau berguna untuk pekerjaan lanjutan. Bedakan apa yang diperiksa/dijalankan dari asumsi atau saran, nyatakan batas yang berpengaruh, dan berhenti untuk meminta input hanya bila kekurangannya mengubah validitas atau arah hasil. Jaga hasil tetap dapat ditinjau manusia.

## Purpose

Menyelesaikan model numerik sederhana secara dapat diperiksa, bukan membangun solver umum yang kompleks.

## When to use

Untuk root finding, integration, interpolation, ODE sederhana, optimization sederhana, atau parameter sweep.

## Input requirements

Perlu governing equation, parameter/units, initial/boundary conditions, domain, tolerance, dan expected benchmark/limit bila tersedia.

## Method selection logic

Pilih algoritma yang sesuai smoothness, dimensionality, constraints, stiffness, error tolerance, dan available libraries. Jelaskan alternatif, stability/convergence dan error; jangan mengasumsikan model fisik.

## Workflow

1. Validasi equation, assumptions, units, dan conditions.
2. Pilih metode dan parameter numeriknya.
3. Uji terhadap benchmark/analytical solution, limiting case, atau convergence study.
4. Jalankan model dan simpan script/config/output/diagnostics.
5. Tinjau stabilitas dan batas interpretasi.

## Scientific checks

Dimensi cocok; refinement/tolerance diperiksa; solusi tidak disajikan sebagai valid tanpa verification.

## Diagnostics

Catat convergence, residual/error estimate, step/grid sensitivity, warning, dan hasil benchmark.

## Failure conditions

Jika governing model, boundary/initial conditions, atau benchmark tidak jelas, berhenti dan minta input. Jangan membuat solver kompleks atau mengklaim verifikasi tanpa benchmark.

## Output contract

`simulation.py`/numerical script, configuration, results, verification notes, plot, dan limits.

## Human checkpoint

Peneliti menyetujui model fisik, parameter, dan kecukupan verification.
