---
name: meta-analysis
description: >-
  Merencanakan dan meninjau meta-analisis: ekstraksi effect size beserta varians, pemilihan model fixed/random-effects, heterogenitas (Q, I², τ²), subgroup/sensitivitas, bias publikasi, dan plot forest/funnel dengan pelacakan data. Use when diminta menggabungkan hasil beberapa studi secara kuantitatif, menafsirkan heterogenitas, atau memeriksa apakah pools efek sah secara statistik dan konseptual.
---

# Meta-analysis

## Tujuan

Menghasilkan sintesis kuantitatif yang sebanding secara konseptual, dapat direproduksi, dan tidak lebih kuat dari data yang mendasarinya.

## Langkah

1. **Uji kelayakan**: apakah pertanyaan, populasi, intervensi/paparan, pembanding, dan outcome cukup mirip untuk digabung? Jangan menggabungkan hanya karena sama-sama "signifikan".
2. **Ekstraksi efek**: ambil effect size dan ukuran varians dari teks/tabel (mis. n, mean, SD, jumlah kejadian, OR/RR/HR dengan CI). Catat lokasi (halaman/tabel) dan satuan. Konversi ke metrik umum bila perlu, dengan rumus yang ditulis eksplisit.
3. **Pilih model**: fixed-effect bila efek yang sebenarnya diasumsikan identik; random-effects bila heterogen. Nyatakan justifikasi dan estimator (mis. DerSimonian–Laird, restricted maximum likelihood).
4. **Heterogenitas**: laporkan Q, df, p, I², dan τ²/τ. Terjemahkan I² dengan hati-hati; jangan menyamakan I² tinggi dengan "hasil salah".
5. **Analisis lanjutan**: subgroup dan meta-regresi hanya bila ditetapkan di protokol dan jumlah studi memadai. Sertakan analisis sensitivitas (keluarkan studi risiko bias tinggi; lihat `risk-of-bias-appraisal`).
6. **Bias publikasi**: funnel plot dan uji Egger bila jumlah studi cukup (mis. ≥10); nyatakan power rendah untuk jumlah kecil.
7. **Visualisasi**: forest plot dengan effect size, CI, weight, dan heterogenitas; funnel plot bila sesuai. Pastikan sumbu dan satuan jelas.
8. **Reproducibility**: simpan tabel ekstraksi mentah, skrip, versi paket/library, dan seed bila ada. Jangan mengubah data mentah.
9. **Interpretasi**: pisahkan signifikansi statistik dari besaran dan relevansi klinis/praktis. Sertakan kepastian bukti (mis. GRADE) secara terpisah dari risiko bias.

## Keluaran

- Tabel ekstraksi dengan provenance per studi.
- Justifikasi model dan metode.
- Forest/funnel plot siap pakai dengan keterangan.
- Ringkasan heterogenitas, sensitivitas, dan bias publikasi.
- Pernyataan batasan dan kepastian bukti.

## Pembatas

- Jangan mengarang angka, CI, atau jumlah studi.
- Jangan menggabungkan outcome yang berbeda skala tanpa justifikasi konversi.
- Jangan menyimpulkan kausalitas dari studi observasional yang digabungkan.
- Jangan menyebut "bukti definitif"; sertakan ketidakpastian.
- Jika data tidak cukup untuk pooling, nyatakan sintesis naratif dan alasannya.

## Skill pendukung

`systematic-review-protocol`, `risk-of-bias-appraisal`, `statistical-analysis`, `scientific-plotting`, `data-inspection`, `evidence-synthesis`, `result-interpretation`.
