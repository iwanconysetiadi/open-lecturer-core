---
name: bibliometric-analysis
description: >-
  Menganalisis peta literatur dari ekspor Scopus/Web of Science: tren publikasi, sitasi, kolaborasi, co-citation, bibliographic coupling, dan co-occurrence kata kunci dengan VOSviewer atau bibliometrix. Use when diminta memetakan literatur dalam jumlah besar, menemukan cluster topik, mengukur pengaruh jurnal/penulis, atau melengkapi tinjauan pustaka dengan analisis bibliometrik.
---

# Bibliometric Analysis

## Tujuan

Menghasilkan peta kuantitatif atas korpus literatur dengan provenance yang jelas dan interpretasi yang tidak berlebihan.

## Langkah

1. **Tentukan ruang lingkup**: pertanyaan pemetaan, database, query persis, rentang tahun, bahasa, dan tanggal ekspor. Simpan string query.
2. **Ekspor metadata**: kolom minimal — DOI, judul, penulis, afiliasi, jurnal, tahun, sitasi, kata kunci, abstract, ISSN, indeksasi. Simpan file ekspor asli apa adanya.
3. **Bersihkan data**: deduplikasi DOI/judul, normalisasi nama penulis dan afiliasi, tangani kata kunci kosong. Catat jumlah sebelum/sesudah tanpa mengubah file asli.
4. **Pilih unit analisis**: dokumen, penulis, sumber jurnal, negara, atau kata kunci. Bedakan analisis performa (tren, sitasi) dari analisis relasi (co-citation, coupling, co-occurrence).
5. **Metrik**: laporkan tren publikasi tahunan, total/rata-rata sitasi, h-index, CiteScore/SJR dengan **sumber dan tahun** (lihat `q1-scopus-paper-review`). Jangan menyamakan metrik jurnal dengan mutu sebuah paper.
6. **Pemetaan**: buat matrix co-citation/bibliographic coupling/co-occurrence; tentukan threshold dan metode clustering (VOSviewer atau bibliometrix/R). Simpan parameter.
7. **Interpretasi cluster**: beri label berdasarkan dokumen inti dan kata kunci, bukan intuisi. Sertakan contoh artikel per cluster sebagai bukti bacaan aktual.
8. **Validasi**: bandingkan cluster dengan bacaan actual dari beberapa paper kunci; lihat `literature-mapping` bila tersedia.
9. **Laporan**: sertakan query, tanggal ekspor, jumlah record, parameter, visualisasi, keterbatasan (database coverage, bias bahasa, self-citation), dan link data bila diizinkan.

## Keluaran

- Metadata ekspor + log pembersihan.
- Tabel metrik dengan sumber dan tahun.
- Visualisasi peta dengan legenda dan parameter.
- Narasi cluster berbasis bukti.
- Daftar keterbatasan.

## Pembatas

- Jangan mengarang jumlah dokumen, sitasi, atau cluster.
- Jangan menyatakan "Q1 = berkualitas" atau memakai kuartil sebagai pengganti penilaian isi.
- Jangan mengklaim "state of the art" hanya dari frekuensi sitasi.
- Jangan menutup bias bahasa/publisher dalam cakupan database.
- Jika alat bibliometrik tidak tersedia, minta data dan nyatakan analisis yang tidak dapat dijalankan.

## Skill pendukung

`literature-mapping`, `deep-research`, `q1-scopus-paper-review`, `reference-management`, `scientific-plotting`, `evidence-synthesis`, `data-inspection`.
