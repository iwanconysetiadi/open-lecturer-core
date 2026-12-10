---
name: question-bank
description: Membuat dan memelihara bank soal terstruktur tanpa database. Gunakan saat tugas melibatkan question bank.
---

## Standar mutu lintas skill

Gunakan panduan khusus skill ini sebagai prosedur inti dan [standar mutu akademik](references/academic-quality.md) sebagai prinsip lintas tugas. Terapkan hanya langkah yang relevan. Untuk tugas mikro, jawab langsung di chat; buat file bila diminta atau berguna untuk pekerjaan lanjutan. Bedakan apa yang diperiksa/dijalankan dari asumsi atau saran, nyatakan batas yang berpengaruh, dan berhenti untuk meminta input hanya bila kekurangannya mengubah validitas atau arah hasil. Jaga hasil tetap dapat ditinjau manusia.

Gunakan bila pengguna meminta bank soal yang dapat dipakai ulang, bukan untuk paket asesmen sekali pakai. Baca blueprint dan soal relevan saja; jangan menulis ulang seluruh bank saat hanya menambah beberapa item.

## Struktur sederhana

Rencanakan learning outcomes, topik, distribusi tuntutan kognitif, kesulitan, format, dan jumlah butir. Buat tabel blueprint sebelum mengisi bank. Pilih format sesuai tujuan: pilihan ganda, benar/salah bila cocok, jawaban singkat, esai, numerik, konseptual, studi kasus, HOTS, atau soal praktikum/lab.

Simpan tiap soal dengan metadata ringkas yang mudah dicari, misalnya: **ID, topik, learning outcome, cognitive level, difficulty, format, estimated time, status**. Simpan metadata sebagai tabel Markdown atau `metadata.csv` bila bank cukup besar; YAML dan database tidak diwajibkan.

Distribusi harus mencerminkan tuntutan nyata, bukan label saja. Soal Analyze membutuhkan analisis; substitusi angka langsung tidak otomatis menjadi Analyze. Sebelum menyetujui bank, buat/cek kunci, rubrik bila perlu, kejelasan, duplikasi, dan kesulitan variasi. Variasi soal harus tetap mengukur outcome yang sama, tidak sekadar mengganti angka, dan semua solusi diperiksa ulang.

## Keamanan

Bank soal ujian aktif dapat bersifat rahasia. Simpan di folder lokal yang diabaikan Git (`workspace/` pada starter ini), jangan commit ke repository publik, dan jangan mengunggahnya ke layanan publik sebelum memahami kebijakan privasi/akses. Human approval diperlukan sebelum butir dipakai.

Gunakan ID stabil dan status draft/reviewed/approved; catat versi, sumber/outcome, dan perubahan tanpa menyimpan data pribadi peserta. Simpan kunci jawaban dengan akses sesuai kebijakan institusi, terpisah bila diperlukan. Sebelum menggunakan ulang soal, periksa kesesuaian kurikulum, kebocoran/eksposur terdahulu, dan aturan keamanan setempat.

## Batas dan hasil

Jika keamanan penyimpanan tidak diketahui, jangan memindahkan bank ujian aktif ke lokasi baru. Keluaran: skema metadata dan butir yang diminta saja, dengan status review jelas; jangan menandai item approved atau menerbitkannya tanpa persetujuan dosen.
