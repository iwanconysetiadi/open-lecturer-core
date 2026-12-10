---
name: curve-fitting
description: Membandingkan dan meninjau model kurva berdasarkan rationale, parameter, residual, uncertainty, dan risiko extrapolation. Gunakan saat tugas melibatkan curve fitting.
---

## Standar mutu lintas skill

Gunakan panduan khusus skill ini sebagai prosedur inti dan [standar mutu akademik](references/academic-quality.md) sebagai prinsip lintas tugas. Terapkan hanya langkah yang relevan. Untuk tugas mikro, jawab langsung di chat; buat file bila diminta atau berguna untuk pekerjaan lanjutan. Bedakan apa yang diperiksa/dijalankan dari asumsi atau saran, nyatakan batas yang berpengaruh, dan berhenti untuk meminta input hanya bila kekurangannya mengubah validitas atau arah hasil. Jaga hasil tetap dapat ditinjau manusia.

## Purpose

Melakukan fit yang dapat direproduksi tanpa memilih model hanya karena R².

## When to use

Untuk calibration, relationship antarvariabel, time response, atau data numerik yang memerlukan model.

## Input requirements

Perlu data x/y dan units, objective, model/fisika yang diketahui, uncertainty/weights, serta rentang berlaku.

## Method selection logic

Dukung linear, polynomial orde rendah, exponential, power law, logarithmic, dan fungsi yang diberikan pengguna. Bandingkan kandidat berdasarkan physics/rationale, identifiability, jumlah parameter, residual pattern, uncertainty, overfit, dan tujuan; R² satu indikator deskriptif, bukan pemilih tunggal.

## Workflow

1. Validasi data dan tulis rationale kandidat.
2. Identifikasi initial values/constraints/weights dan persetujuannya.
3. Fit hanya kandidat yang disetujui; laporkan estimasi parameter dan ketidakpastian.
4. Periksa residual, goodness-of-fit, sensitivity, convergence, dan batas rentang.
5. Buat plot data-fit, uncertainty bila ada, dan residual.

## Scientific checks

Unit dan arti parameter konsisten; tidak extrapolate melewati dukungan data tanpa label; precision mengikuti uncertainty.

## Diagnostics

Laporkan residual pattern, covariance/SE atau keterbatasannya, convergence, R² (jika tepat), jumlah observasi, dan model perbandingan.

## Failure conditions

Jika model rationale, units, atau data tidak cukup, jangan fit sebagai jawaban ilmiah. R² tinggi tidak mengatasi misspecification.

## Output contract

`fitting.md`, parameter table, script, fit/residual figures, metadata model, dan limitation.

## Human checkpoint

Peneliti menyetujui model yang bermakna dan batas interpretasinya.
