---
name: beamer-presentation
description: Membuat source presentasi akademik Beamer (.tex) dan PDF dari slide map yang disetujui. Gunakan saat tugas melibatkan beamer presentation.
---

## Standar mutu lintas skill

Gunakan panduan khusus skill ini sebagai prosedur inti dan [standar mutu akademik](references/academic-quality.md) sebagai prinsip lintas tugas. Terapkan hanya langkah yang relevan. Untuk tugas mikro, jawab langsung di chat; buat file bila diminta atau berguna untuk pekerjaan lanjutan. Bedakan apa yang diperiksa/dijalankan dari asumsi atau saran, nyatakan batas yang berpengaruh, dan pertahankan keputusan akademik pada dosen/penulis.

## Tujuan dan routing

Gunakan saat pengguna meminta deck akademik siap dipresentasikan dengan source LaTeX Beamer. Gunakan `slide-architecture` untuk membuat atau menyetujui alur/peta slide; setelah peta disetujui, gunakan skill ini untuk mengisi frame, menghasilkan `.tex`, dan mengompilasi PDF bila engine tersedia. Untuk permintaan outline saja, jangan membuat deck.

Template default untuk deck: `assets/templates/open-lecturer-slides/`. Ini deck Beamer 16:9 yang ditata pada kanvas tetap 160 × 90 mm (TikZ), bukan layout Beamer bawaan. Baca `README.md` di folder itu, salin `gaya.tex` dan `identitas.tex` ke folder deck, lalu susun slide dengan makro `\begin{kanvas}`, `\kepala`, `\kotak`, `\kotakwarna`, `\kaki`, dan `\halamanjudul`. Tersedia dua palet siap pakai: `lecture` (teal `00796B` / biru `0A4FD0`) dan `academic-seminar` (biru `0A4FD0` / violet `7B3FE4`); pilih satu per deck dan jangan mencampur keduanya dalam satu deck. Pada awal deck tanyakan/pilih palet bila pengguna belum menyebutkannya. Jangan memakai tema Beamer lain, palet karangan sendiri, atau layout bullet bawaan Beamer. Jika pengguna memberikan template institusi, ikuti template tersebut dan abaikan default ini.

## Input dan checkpoint

Gunakan slide map/outline, tujuan presentasi, audiens, durasi, sumber konten, figur/tabel/rumus, bahasa, dan metadata yang tersedia. Jika outline belum disetujui dan deck cukup panjang, tampilkan struktur ringkas dan tunggu persetujuan sebelum membangun seluruh deck. Untuk tugas kecil dengan outline yang sudah jelas, lanjutkan tanpa checkpoint tambahan.

Metadata seperti nama, institusi, pembimbing, tanggal, dan logo hanya diambil dari sumber/pengguna. Jangan mengarang. Jangan mengubah kesimpulan ilmiah saat memadatkan materi.

## Aturan penulisan slide

1. Satu pesan utama per frame; judul menyatakan isi atau temuan, bukan label generik.
2. Pilih layout berdasarkan fungsi informasi. Hindari paragraf rapat. Daftar ditulis sebagai baris `\node` di kanvas (atau kartu berisi beberapa baris), bukan `itemize` Beamer bawaan; `itemize` menambah margin sendiri dan merusak kanvas.
3. Prioritaskan figur/data asli dari sumber. Pertahankan nomor, caption, satuan, legenda, dan provenance; jangan membuat ulang gambar sehingga mengubah isi.
4. Rumus ditampilkan hanya bila mendukung pesan; definisikan simbol dan batasi derivasi sesuai waktu/audiens.
5. Untuk hasil, pertahankan angka, uncertainty, dan batas interpretasi. Bedakan hasil dari rekomendasi dan jangan mengklaim kausalitas/kebaruan tanpa dasar.
6. Hindari kepadatan dengan membagi frame bila perlu. Jangan mengecilkan font semata-mata agar semua konten muat.
7. Gunakan istilah dan translasi konsisten; bila deck beda bahasa dari sumber, pertahankan nama variabel dan istilah teknis sesuai konvensi bidang.
8. Jika deck memuat slide daftar isi/agenda, susun sebagai daftar level bagian (`1.1`, `1.2`, ...) di kanvas dengan `\kepala` dan baris `\node`; jangan memakai `\tableofcontents` Beamer dan jangan menampilkan subbagian (`1.2.1`, ...).

## Source dan kompilasi

- Simpan `main.tex` di `workspace/<nama-project>/final/`; simpan figur dan dependency lokal pada subfolder dengan path relatif. Pertahankan file sumber pengguna.
- Untuk setiap deck, salin `gaya.tex` dan `identitas.tex` dari folder skill `assets/templates/open-lecturer-slides/` ke folder final atau subfolder lokal yang dirujuk dengan path relatif. Jangan menaruh path absolut di dalam `.tex` atau bergantung pada TeX search path mesin tertentu.
- Definisikan `aksen` dan `aksendua` sebelum `\input{gaya}`; gaya.tex sengaja tidak menetapkan palet. Contoh yang sudah teruji ada di `lecture.tex` dan `academic-seminar.tex` pada folder template.
- Periksa ketersediaan `xelatex`, paket, dan font sebelum compile. Template memakai `helvet` (Helvetica), `microtype`, `tikz`, dan `amsmath`; pilih font yang benar-benar tersedia dan gunakan `xeCJK` hanya bila teks CJK diperlukan.
- Kompilasi dua kali (`xelatex` dijalankan berturut-turut). Kanvas memakai anchor `current page`, sehingga pass pertama masih menggeser posisi dan pass kedua yang benar; jangan menilai hasil dari pass pertama.
- Jalankan kompilasi ulang bila diperlukan untuk nomor frame/cross-reference. Periksa log untuk error, font yang hilang, referensi/aset yang tidak ditemukan, serta overflow `Overfull \hbox`/`\vbox`. Jangan menutupi error dengan mengabaikan log.
- Jika PDF dapat dirender, periksa seluruh frame: clipping/overlap, kepadatan, keterbacaan dari layar presentasi, rumus, figur/caption, tabel, nomor frame, dan konsistensi palet. Compile sukses saja bukan visual QA.

## Kepemilikan dan atribusi

`gaya.tex` dan `identitas.tex` adalah template internal proyek, bukan paket pihak ketiga; tidak ada file lisensi pihak lain yang perlu disertakan. Jangan mengganti template ini dengan tema dari internet, dan jangan menghapus komentar kepemilikan di dalam `gaya.tex`. Perubahan pada template harus tetap kompatibel dengan contoh `lecture.tex` dan `academic-seminar.tex`. Konten akademik pengguna tetap milik pengguna.

## Batas dan hasil

Jika source/figure penting tidak tersedia, tandai `[INFORMASI DIPERLUKAN]` atau `[REFERENSI DIPERLUKAN]`; jangan mengisi klaim dari dugaan. Keluaran mengikuti permintaan: `.tex` saja, atau `.tex` bersama PDF hasil compile. Laporkan engine/metode yang benar-benar dipakai, QA yang dilakukan/tidak tersedia, dan isu terbuka. Sebut hasil siap ditinjau manusia, bukan siap publikasi otomatis. Dosen/penulis memeriksa isi, metadata, dan kecocokan presentasi sebelum dipakai.
