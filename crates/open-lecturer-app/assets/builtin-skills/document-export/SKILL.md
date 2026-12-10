---
name: document-export
description: Menyiapkan source LaTeX dan PDF akademik hasil compile dengan pemeriksaan visual. Gunakan saat tugas melibatkan document export.
---

## Standar mutu lintas skill

Gunakan panduan khusus skill ini sebagai prosedur inti dan [standar mutu akademik](references/academic-quality.md) sebagai prinsip lintas tugas. Terapkan hanya langkah yang relevan. Untuk tugas mikro, jawab langsung di chat; buat file bila diminta atau berguna untuk pekerjaan lanjutan. Bedakan apa yang diperiksa/dijalankan dari asumsi atau saran, nyatakan batas yang berpengaruh, dan berhenti untuk meminta input hanya bila kekurangannya mengubah validitas atau arah hasil. Jaga hasil tetap dapat ditinjau manusia.

Untuk naskah akademik yang membutuhkan tata letak rapi, persamaan, tabel, sitasi, atau format siap cetak, LaTeX adalah source layout utama. PDF dibuat dengan mengompilasi `.tex`; jangan memakai Word/DOCX sebagai perantara. Pertahankan Markdown sumber bila ada, tetapi jangan menganggapnya sebagai source final layout bila pengguna meminta alur LaTeX.

## Sebelum ekspor

Pastikan file sumber diketahui. Untuk PDF, ikuti preferensi LaTeX: siapkan `.tex`, lalu hasilkan `.pdf` darinya. Jika pengguna hanya meminta `.tex`, jangan compile PDF kecuali diminta. Simpan source `.tex` bersama PDF agar dokumen dapat diedit dan dibuat ulang. DOCX hanya target opsional bila diminta eksplisit.

Pertahankan isi, heading, tabel, metadata, citation, caption/figure references, persamaan, dan bibliography. Jangan membuat citation yang tidak ada di source. Periksa struktur sebelum konversi dan catat tool/metode yang benar-benar digunakan.

Buat inventaris singkat untuk file sumber dan dependency lokal yang dirujuk (gambar, `.bib`, kelas/style khusus). Kerjakan pada salinan/output baru; jangan menimpa sumber. Bandingkan heading, elemen bernomor, tabel, figur, persamaan, sitasi, dan entri referensi sumber terhadap hasil sebelum finalisasi. Jika elemen hilang atau ambiguity memengaruhi makna, hentikan perubahan terkait dan minta keputusan pengguna.

- **LaTeX (`.tex`):** source layout yang dapat diedit. Gunakan struktur minimal; pisahkan section, `figures/`, atau `.bib` hanya bila panjang dan kebutuhan naskah memerlukannya. Atur `\setcounter{tocdepth}{1}` agar daftar isi hanya memuat bab dan bagian (`1.1`, `1.2`, ...), bukan subbagian (`1.2.1`, ...). Terapkan pada setiap source dan template yang menghasilkan daftar isi.
- **PDF (`.pdf`):** format baca/distribusi yang dikompilasi dari `.tex`; bukan source untuk revisi layout berikutnya.
- **Markdown (`.md`):** pertahankan source yang sudah diberikan pengguna; jangan menimpanya saat membuat versi LaTeX.
- **DOCX (`.docx`):** buat hanya bila diminta, terutama saat pengguna perlu mengedit melalui pengolah kata.

Untuk naskah jurnal, mulai dari template bawaan `assets/templates/journal/` (satu folder per gaya venue: `umum` sebagai default, `ieee`, `elsevier`, `elsevier/cas`, `springer`, `acm`, `apa7`, `aps-aip`, `acs`). Baca `README.md` di folder itu untuk kelas, urutan kompilasi, dan paket yang dibutuhkan. Salin seluruh folder (bukan hanya `main.tex`), tulis isi di `isi.tex`, dan biarkan `pustaka.bib` sebagai bibliography. Jangan mengganti kelas venue dengan `article` hanya agar cepat kompilasi; `umum` hanya untuk naskah tanpa venue atau bila pengguna meminta format bebas. Untuk buku, laporan, atau dokumen yang memerlukan kelas khusus, ikuti template yang diberikan pengguna. Isi metadata hanya dari sumber pengguna, dan pertahankan placeholder `[INFORMASI DIPERLUKAN]` bila datanya belum ada.

Periksa engine LaTeX dan paket yang tersedia sebelum compile. Format contoh memakai `inputenc`, `fontenc`, dan `lmodern`; gunakan `pdflatex` bila tersedia dan sesuai. Jika template atau isi dokumen memerlukan engine lain, pilih yang kompatibel. Jangan memasang dependency atau mengirim dokumen ke layanan eksternal tanpa diminta. Jika engine/paket tidak tersedia, siapkan `.tex` bila diminta dan berikan cara compile paling sederhana; jangan mengklaim PDF telah dibuat.

Jika pengguna meminta template eksternal seperti ModernBasicBook, ikuti lisensi dan atribusinya. Isi naskah pengguna tetap milik pengguna.

## Build dan kesiapan rilis

- Gunakan build yang dapat diulang dari source final. Jalankan kompilasi tambahan bila diperlukan agar daftar isi, bibliography, sitasi, dan cross-reference diperbarui; periksa log sampai tidak ada error atau warning penting yang belum dijelaskan.
- Pastikan path aset dan bibliography valid dan relatif terhadap paket final, atau sertakan dependency lokal yang diperlukan. Jangan meninggalkan path absolut mesin kerja atau placeholder metadata yang tidak sengaja.
- Jika tersedia, periksa ekstraksi teks PDF untuk urutan baca dan kehilangan konten penting, selain pemeriksaan visual. Gunakan validator khusus hanya jika diperlukan dan tersedia; jangan mengklaim PDF/A, aksesibilitas formal, atau kepatuhan format penerbit tanpa verifikasi yang sesuai.
- Tandai status terpisah: integritas konten, hasil kompilasi, QA visual, reproducibility/dependency, dan isu terbuka. Sebut hasil **siap ditinjau manusia**, bukan siap publikasi, kecuali persyaratan tujuan publikasi memang diketahui dan diperiksa.

## Visual QA

Jika PDF dapat dirender atau dibuka, periksa overflow/clipping, persamaan, lebar tabel, posisi/caption figur, hierarki heading, halaman kosong, nomor halaman, bibliografi, dan keterbacaan. Compile sukses tidak menjamin layout benar. Jumlah halaman aktual hanya boleh dilaporkan setelah memeriksa PDF.

Simpan file final di `workspace/<nama-project>/final/`. Untuk alur PDF via LaTeX, simpan `.tex` dan `.pdf`; pertahankan source Markdown yang telah ada. Laporkan file, engine/metode, status pemeriksaan di atas, dan hal yang belum diverifikasi. Minta manusia memeriksa hasil sebelum berbagi atau publikasi. Jangan mengubah klaim ilmiah saat memperbaiki format.

## Batas dan hasil

Jika source, dependency, atau engine tidak tersedia, hentikan klaim keberhasilan dan laporkan blocker spesifik. Keluaran minimum mengikuti target yang diminta; untuk PDF, sertakan source LaTeX dan status setiap QA gate.
