---
name: beamer-presentation
description: Membuat source presentasi akademik Beamer (.tex) dan PDF dari slide map yang disetujui.
---

## Standar mutu lintas skill

Gunakan panduan khusus skill ini sebagai prosedur inti dan [standar mutu akademik](references/academic-quality.md) sebagai prinsip lintas tugas. Terapkan hanya langkah yang relevan. Untuk tugas mikro, jawab langsung di chat; buat file bila diminta atau berguna untuk pekerjaan lanjutan. Bedakan apa yang diperiksa/dijalankan dari asumsi atau saran, nyatakan batas yang berpengaruh, dan pertahankan keputusan akademik pada dosen/penulis.

## Tujuan dan routing

Gunakan saat pengguna meminta deck akademik siap dipresentasikan dengan source LaTeX Beamer. Gunakan `slide-architecture` untuk membuat atau menyetujui alur/peta slide; setelah peta disetujui, gunakan skill ini untuk mengisi frame, menghasilkan `.tex`, dan mengompilasi PDF bila engine tersedia. Untuk permintaan outline saja, jangan membuat deck.

Template default untuk deck: Gunakan theme vendored `assets/templates/beamerthemeAcademic.sty` bersama `assets/templates/LICENSE`. Theme ini Academic Beamer Theme v1.5 dari [Beamer Academic](https://github.com/Faust-Donf/beamer-academic). Salin theme dan lisensinya ke folder output deck; jika pengguna memberikan template institusi, ikuti template tersebut. Gunakan prinsip visual/layout-nya: sampul, daftar isi bila perlu, pemisah bagian, teks, kombinasi teks-figur, rumus, tabel, gambar besar, kotak kesimpulan, dan penutup. Sesuaikan bahasa, istilah, jumlah slide, serta urutan dengan kebutuhan pengguna; jangan menyalin aturan khusus bahasa atau skenario tesis secara kaku. Jika pengguna memberikan template institusi tertentu, ikuti template itu.

## Input dan checkpoint

Gunakan slide map/outline, tujuan presentasi, audiens, durasi, sumber konten, figur/tabel/rumus, bahasa, dan metadata yang tersedia. Jika outline belum disetujui dan deck cukup panjang, tampilkan struktur ringkas dan tunggu persetujuan sebelum membangun seluruh deck. Untuk tugas kecil dengan outline yang sudah jelas, lanjutkan tanpa checkpoint tambahan.

Metadata seperti nama, institusi, pembimbing, tanggal, dan logo hanya diambil dari sumber/pengguna. Jangan mengarang. Jangan mengubah kesimpulan ilmiah saat memadatkan materi.

## Aturan penulisan slide

1. Satu pesan utama per frame; judul menyatakan isi atau temuan, bukan label generik.
2. Pilih layout berdasarkan fungsi informasi. Hindari paragraf rapat, tetapi jangan melarang bullet secara mutlak; gunakan daftar bila memang paling jelas.
3. Prioritaskan figur/data asli dari sumber. Pertahankan nomor, caption, satuan, legenda, dan provenance; jangan membuat ulang gambar sehingga mengubah isi.
4. Rumus ditampilkan hanya bila mendukung pesan; definisikan simbol dan batasi derivasi sesuai waktu/audiens.
5. Untuk hasil, pertahankan angka, uncertainty, dan batas interpretasi. Bedakan hasil dari rekomendasi dan jangan mengklaim kausalitas/kebaruan tanpa dasar.
6. Hindari kepadatan dengan membagi frame bila perlu. Jangan mengecilkan font semata-mata agar semua konten muat.
7. Gunakan istilah dan translasi konsisten; bila deck beda bahasa dari sumber, pertahankan nama variabel dan istilah teknis sesuai konvensi bidang.
8. Jika deck memuat slide daftar isi/agenda, batasi hingga level bagian (`1.1`, `1.2`, ...); jangan menampilkan subbagian (`1.2.1`, ...). Gunakan `\setcounter{tocdepth}{1}` atau batasan yang setara pada template.

## Source dan kompilasi

- Simpan `main.tex` di `workspace/<nama-project>/final/`; simpan figur dan dependency lokal pada subfolder dengan path relatif. Pertahankan file sumber pengguna.
- Untuk setiap deck, salin `beamerthemeAcademic.sty` dan `LICENSE` dari folder skill `assets/templates/` ke folder final atau subfolder lokal yang dirujuk dengan path relatif. Jangan menaruh path absolut di dalam `.tex` atau bergantung pada TeX search path mesin tertentu. Jangan mengunduh versi upstream lain kecuali pengguna meminta pembaruan.
- Periksa ketersediaan `xelatex`, paket, dan font sebelum compile. Theme rujukan memakai XeLaTeX; pilih font yang benar-benar tersedia, dan gunakan `xeCJK` hanya bila teks CJK diperlukan. Jangan memakai nama font dari template tanpa memeriksa ketersediaannya.
- Gunakan `\usepackage{beamerthemeAcademic}` dan pilih warna theme melalui macro yang disediakan. Ganti label cover bawaan berbahasa Tionghoa dengan `\setcoverlabels{...}{...}{...}` yang sesuai bahasa deck; isi author/institute/date/supervisor/major hanya dari metadata yang tersedia. Gunakan XeLaTeX, tetapi muat `xeCJK` dan font CJK hanya bila konten memerlukannya.
- Jalankan kompilasi ulang bila diperlukan untuk nomor frame/cross-reference. Periksa log untuk error, font yang hilang, referensi/aset yang tidak ditemukan, serta overflow `Overfull \hbox`/`\vbox`. Jangan menutupi error dengan mengabaikan log.
- Jika PDF dapat dirender, periksa seluruh frame: clipping/overlap, kepadatan, keterbacaan dari layar presentasi, rumus, figur/caption, tabel, nomor frame, dan konsistensi theme. Compile sukses saja bukan visual QA.

## Lisensi dan atribusi

Theme vendored menyatakan lisensi MIT; setiap paket final yang memuat `.sty` harus menyertakan file `LICENSE` bersamanya. Jangan menghapus attribution/copyright notice. Jika melakukan perubahan pada theme, tandai modifikasi dan jangan mengklaim kode asli sebagai karya proyek. Konten akademik pengguna tetap milik pengguna.

## Batas dan hasil

Jika source/figure penting tidak tersedia, tandai `[INFORMASI DIPERLUKAN]` atau `[REFERENSI DIPERLUKAN]`; jangan mengisi klaim dari dugaan. Keluaran mengikuti permintaan: `.tex` saja, atau `.tex` bersama PDF hasil compile. Laporkan engine/metode yang benar-benar dipakai, QA yang dilakukan/tidak tersedia, dan isu terbuka. Sebut hasil siap ditinjau manusia, bukan siap publikasi otomatis. Dosen/penulis memeriksa isi, metadata, dan kecocokan presentasi sebelum dipakai.
