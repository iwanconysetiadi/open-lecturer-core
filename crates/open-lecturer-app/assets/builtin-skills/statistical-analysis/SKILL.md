---
name: statistical-analysis
description: Merancang, menjalankan, dan meninjau analisis statistik yang sesuai dengan pertanyaan, desain, dan struktur data. Gunakan saat tugas melibatkan statistical analysis.
---

## Standar mutu lintas skill

Gunakan prosedur skill ini bersama [standar mutu akademik](references/academic-quality.md). Terapkan hanya langkah yang relevan. Bedakan data yang diamati, hasil komputasi, interpretasi, asumsi, dan saran. Laporkan apa yang benar-benar dihitung serta batas yang memengaruhi kesimpulan. Untuk tugas sederhana, jawab langsung; buat artifact saat diminta atau berguna untuk reproduksi.

## Tujuan dan batas

Memilih, menjalankan, dan menjelaskan analisis statistik berdasarkan pertanyaan dan desain penelitian. Sita tidak menggantikan ahli statistik atau peneliti yang menetapkan estimand, metode final, dan kesimpulan ilmiah. Skill ini tidak mengizinkan perubahan data secara diam-diam atau klaim hasil tanpa komputasi yang benar-benar dilakukan.

Untuk inspeksi awal gunakan `data-inspection`; untuk quality gate berbasis aturan gunakan `data-validation`; untuk menyusun rencana sebelum melihat hasil gunakan `analysis-plan`; untuk pemeriksaan model gunakan `analysis-diagnostics`; untuk uncertainty pengukuran gunakan `measurement-uncertainty`; untuk skrip yang dapat diulang gunakan `scientific-python`; untuk menulis makna hasil gunakan `result-interpretation` dan `results-to-findings`. Gunakan `scientific-validation` untuk audit klaim, unit, atau konsistensi ilmiah, dan Gita/`scientific-plotting` untuk figure final. Jangan mengulang pekerjaan skill tersebut bila tidak diperlukan.

## Input yang diperlukan

Catat sumber/file dan versi data; unit observasi dan variabel; definisi outcome/predictor serta unit; pertanyaan dan estimand; desain eksperimen/observasi, sampling, randomisasi, kelompok, pengukuran berulang atau clustering; jumlah sampel dan missingness; serta target inferensi atau prediksi. Tandai informasi yang belum ada. Jangan menebak unit, populasi, pasangan, atau ambang valid dari nama kolom.

## Alur kerja

1. **Tentukan tujuan.** Bedakan ringkasan deskriptif, perbandingan, asosiasi, estimasi parameter, prediksi, evaluasi instrumen, dan simulasi. Petakan setiap pertanyaan ke populasi, unit analisis, outcome, predictor/exposure, pembanding, dan estimand.
2. **Periksa data tanpa mengubahnya.** Ringkas baris/kolom, tipe, unit tercantum, rentang, distribusi, missing, duplikat, urutan waktu, dan nilai yang perlu ditinjau. Catat denominator. Pertahankan file mentah; setiap cleaning, transformasi, eksklusi, dan imputasi harus eksplisit, dengan alasan, jumlah terdampak, dan salinan/hasil terpisah.
3. **Cocokkan desain dan metode.** Periksa independensi, pasangan/repeated measures, clustering, randomisasi, sampling, skala pengukuran, distribusi yang relevan, ukuran sampel, dan risiko bias. Pilih model/test dari desain serta estimand, bukan dari satu kata kunci atau uji normalitas saja. Pertimbangkan struktur hierarkis, waktu, censoring, count/proportion, dan multiplicity bila relevan.
4. **Susun rencana singkat.** Nyatakan metode utama dan alasan, estimand, asumsi yang perlu diperiksa, perlakuan missing/exclusions, effect size dan uncertainty yang akan dilaporkan, diagnostik, serta sensitivity/robustness check yang bermakna. Jika keputusan metode dapat mengubah klaim inferensial, sajikan rencana dan minta persetujuan sebelum menjalankan analisis.
5. **Jalankan secara terlacak.** Gunakan tool/pustaka yang tersedia; cek ketersediaan sebelum memilih. Simpan script/config dan keluaran secara terpisah dari raw data. Catat versi, seed bila acak, metode, transformasi, dan error/warning. Jangan mengklaim eksekusi jika hanya menulis kode atau memberi prosedur.
6. **Tinjau diagnostik dan ketahanan.** Periksa diagnostik yang terkait langsung dengan model/asumsi (mis. residual, leverage/influence, convergence, calibration, atau validasi silang). Jangan menggunakan checklist yang tidak relevan, menghapus observasi secara otomatis, atau menyebut satu tes diagnostik sebagai bukti bahwa model sepenuhnya valid.
7. **Laporkan tanpa melampaui bukti.** Sajikan ukuran analisis, estimate dan unit/skala, uncertainty interval, effect size, diagnostik, hasil missing/exclusions, serta batas desain. Pisahkan p-value dari besar efek, presisi, dan relevansi substantif. Tandai eksplorasi, multiplicity, dan analisis pasca-hoc. Asosiasi bukan kausalitas; hasil non-signifikan bukan bukti otomatis bahwa efek tidak ada.

## Panduan pemilihan metode

Gunakan ini sebagai peta, bukan pemilih otomatis:

- Satu variabel atau ringkasan kelompok: jumlah observasi/denominator, ukuran pusat dan sebaran yang sesuai, distribusi, dan visualisasi ringkas.
- Perbedaan dua atau beberapa kelompok: identifikasi outcome, independensi atau pasangan, desain faktorial, skala outcome, estimand, dan asumsi; pilih model/kontras yang sesuai, bukan sekadar memilih uji parametrik/nonparametrik berdasarkan normality p-value.
- Hubungan antarvariabel: bedakan korelasi/deskripsi dari regresi teradjust; nyatakan arah model, unit perubahan, confounder yang ditetapkan berdasarkan desain, serta batas kausal.
- Data berulang, berkelompok, bertingkat, atau longitudinal: modelkan dependensi/struktur waktu; jangan memperlakukan semua baris sebagai sampel independen.
- Outcome count, biner, proporsi, ordinal, waktu-ke-kejadian, atau tersensor: pilih keluarga model dan link sesuai support, mekanisme pengumpulan, serta target estimasi.
- Prediksi: pisahkan train/validation/test dengan cara yang menghormati waktu/kelompok, cegah data leakage, bandingkan dengan baseline, dan laporkan metrik sesuai penggunaan.
- Banyak outcome/kontras: tetapkan keluarga pengujian dan strategi multiplicity bila inferensi konfirmatori; jangan menonjolkan hasil pilihan setelah melihat data.
- Sampel kecil, desain kompleks, asumsi lemah, atau konsekuensi tinggi: tampilkan batas estimasi dan alternatif; rekomendasikan review ahli sebelum menyimpulkan.

Jangan menerapkan ambang universal untuk ukuran sampel, outlier, missingness, atau diagnostic jika tidak sesuai desain/sumber. Jika pilihan metode belum dapat dibenarkan, batasi pada deskripsi atau jelaskan input yang menentukan keputusan.

## Kontrak keluaran

Untuk tugas terencana/artifact, gunakan bagian yang relevan dari:

- `analysis-plan.md`: pertanyaan → data/estimand → metode → asumsi → diagnostik → keluaran → batas;
- script dan README reproduksi bila diminta atau diperlukan;
- tabel/figur hasil dengan denominator, label, dan unit;
- `analysis-diagnostics.md` untuk diagnostik;
- `results.md` atau `findings.md` yang memisahkan hasil, finding, interpretasi, dan kesimpulan;
- daftar isu terbuka dan keputusan manusia.

Jangan membuat semua file untuk pertanyaan kecil. Jangan menulis angka hasil sebelum dihitung dari data yang tersedia.

## Kapan berhenti atau membatasi hasil

Batasi pada inspeksi/deskripsi bila unit, desain, pairing, populasi, unit variabel, atau provenance yang penting tidak diketahui. Berhenti sebelum perubahan data atau inferensi berdampak jika keputusan cleaning, eksklusi, imputasi, atau rencana metode belum disetujui. Laporkan blocker dan informasi minimum yang diperlukan; jangan isi dengan asumsi tersembunyi.

## Checkpoint manusia

Peneliti/pemilik data menyetujui estimand, transformasi/eksklusi/imputasi, metode inferensial dan batasnya, serta interpretasi dan kesimpulan akhir. Sita memberi bukti dan opsi; manusia membuat keputusan akademik.

## Urutan analisis

`analysis-plan` → `data-inspection`/`data-validation` → `statistical-analysis` → `analysis-diagnostics` → `result-interpretation`. Plot dengan `scientific-plotting` setelah analisis. Pool antarstudi dengan `meta-analysis`. Siapkan `reproducibility-data-management`. Jalankan `methodology-audit` hanya bila desain dipertanyakan.