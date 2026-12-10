---
name: result-interpretation
description: Memisahkan observasi, hasil statistik/model, interpretasi, dan kesimpulan ilmiah. Gunakan saat tugas melibatkan result interpretation.
---

## Standar mutu lintas skill

Gunakan panduan khusus skill ini sebagai prosedur inti dan [standar mutu akademik](references/academic-quality.md) sebagai prinsip lintas tugas. Terapkan hanya langkah yang relevan. Untuk tugas mikro, jawab langsung di chat; buat file bila diminta atau berguna untuk pekerjaan lanjutan. Bedakan apa yang diperiksa/dijalankan dari asumsi atau saran, nyatakan batas yang berpengaruh, dan berhenti untuk meminta input hanya bila kekurangannya mengubah validitas atau arah hasil. Jaga hasil tetap dapat ditinjau manusia.

## Purpose

Membantu pembacaan hasil tanpa mengubahnya menjadi klaim di luar evidence.

## When to use

Setelah computation/diagnostics, saat menyusun results atau discussion.

## Input requirements

Idealnya tersedia provenance data, unit analisis, research question/estimand, metode dan versi script, output numerik, ukuran sampel yang dianalisis, missing/exclusions, diagnostics, uncertainty, dan limitations. Bila sebagian tidak ada, nyatakan dampaknya; jangan menyiratkan pemeriksaan yang belum dilakukan.

## Method selection logic

Bedakan **OBSERVATION**, **STATISTICAL RESULT**, **MODEL RESULT**, **INTERPRETATION**, dan **SCIENTIFIC CONCLUSION**. Sesuaikan bahasa dengan design, estimand, uncertainty, sample, dan diagnostic status. Association bukan kausalitas; estimate bukan fakta universal. Bandingkan hasil hanya pada skala, populasi, kondisi, dan periode yang sepadan.

## Workflow

1. Cocokkan angka, denominator, unit, dan plot ke output yang benar-benar tersedia; catat basis perbandingan dan jumlah observasi analisis.
2. Nyatakan estimasi/observasi secara netral dengan skala yang bermakna, uncertainty/interval, dan status diagnostik.
3. Bedakan signifikansi statistik, besaran efek, ketepatan estimasi, dan relevansi substantif. Nilai p bukan ukuran efek atau probabilitas hipotesis benar; hasil tidak signifikan bukan bukti otomatis bahwa efek tidak ada. Klaim kesetaraan memerlukan desain dan analisis kesetaraan yang sesuai.
4. Berikan interpretasi bersyarat, pertimbangkan penjelasan alternatif dan batas desain; klaim kausal memerlukan identifikasi kausal yang dibenarkan desain/asumsi.
5. Catat analisis eksploratori, multiplicity, atau perubahan pasca-hoc bila relevan. Tandai conclusion sebagai keputusan peneliti, bukan keluaran mekanis statistik.

## Scientific checks

Laporkan hasil negatif/uncertain dan interval yang lebar; jangan mengubah pembulatan atau significant figures sehingga memberi kesan presisi berlebih. Pastikan teks konsisten dengan tabel/figur dan conclusion tidak melampaui metode, diagnostics, atau evidence.

## Diagnostics

Tautkan tiap klaim empiris ke output tabel/figur atau lokasi data yang dapat ditemukan. Cantumkan residual/assumption checks yang relevan, uncertainty, definisi kelompok/denominator, dan scope dataset; jangan gunakan checklist diagnostik yang tidak sesuai metode.

## Failure conditions

Jika provenance, method, atau diagnostics tidak ada, batasi ke deskripsi dan tandai review required.

## Output contract

Jawaban ringkas atau, bila artifact diminta, `results.md` dan `interpretation.md` dengan status hasil yang eksplisit. Pisahkan hasil yang dihitung dari interpretasinya; sertakan rujukan ke output sumber dan batas yang belum terselesaikan.

## Human checkpoint

Peneliti memutuskan makna ilmiah dan kesimpulan final.
