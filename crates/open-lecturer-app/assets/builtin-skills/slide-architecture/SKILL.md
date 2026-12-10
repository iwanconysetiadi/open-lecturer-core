---
name: slide-architecture
description: Merancang alur pedagogis, peta slide, dan rencana visual untuk presentasi akademik sebelum deck dibuat. Gunakan saat tugas melibatkan slide architecture.
---

## Standar mutu lintas skill

Gunakan panduan khusus skill ini sebagai prosedur inti dan [standar mutu akademik](references/academic-quality.md) sebagai prinsip lintas tugas. Terapkan hanya langkah yang relevan. Untuk tugas mikro, jawab langsung di chat; buat file bila diminta atau berguna untuk pekerjaan lanjutan. Bedakan apa yang diperiksa/dijalankan dari asumsi atau saran, nyatakan batas yang berpengaruh, dan jaga hasil tetap dapat ditinjau manusia.

Gunakan saat merancang struktur presentasi atau deck kuliah. Jangan memuat satu textbook penuh hanya untuk membuat outline. Mulai dari learning outcomes, audiens, pengetahuan awal, durasi, tujuan presentasi, dan pesan utama; tanyakan hanya informasi yang benar-benar belum tersedia dan dapat mengubah arah atau validitas hasil.

## Rancang

1. Tetapkan satu core message, audiens, pengetahuan awal, learning outcomes, konteks penggunaan, dan durasi. Bedakan tujuan mengajar dari sekadar cakupan topik.
2. Petakan dependency antar-konsep. Tandai prasyarat yang sudah diasumsikan, yang perlu diaktifkan ulang, dan yang harus diajarkan sebelum konsep lanjutan. Jangan menyajikan abstraksi sebelum mahasiswa memiliki pijakan yang cukup.
3. Pilih mode yang sesuai: **Concept Lecture**, **Mathematical Lecture**, **Engineering Lecture**, **Problem-Solving Lecture**, **Review Lecture**, **Introductory Lecture**, atau **Advanced Lecture**. Mode adalah penekanan desain, bukan template kaku; gabungkan mode bila tujuan dan audiens menuntutnya.
4. Susun progression yang masuk akal, misalnya _phenomenon → concept → model → equation → interpretation → example → application_. Mulai dari pertanyaan, demonstrasi, data, kasus, atau masalah autentik bila itu lebih tepat. Jangan memaksakan alur baku.
5. Beri setiap slide tepat satu **instructional purpose** yang dapat dijelaskan dalam satu kalimat. Kosakata fungsi yang dapat dipilih: **Hook, Learning Goal, Phenomenon, Concept, Model, Derivation, Equation Interpretation, Diagram, Worked Example, Comparison, Misconception Check, Prediction, Application, Case Study, Summary, Transfer Question**. Tidak semua fungsi harus dipakai; pilih sesuai materi dan tujuan.
6. Susun satu pesan utama per slide dan tandai bukti, visual, persamaan, atau aktivitas yang mendukungnya. Perkirakan jumlah slide dari durasi, kompleksitas, derivasi, tanya jawab, dan demonstrasi. Jumlah slide adalah estimasi, bukan kuota.
7. Bangun model mental sebelum memadatkan materi menjadi rumus atau bullet. Pecah derivasi panjang menjadi langkah konseptual. Untuk setiap persamaan penting, rencanakan definisi simbol, asumsi, makna parameter/tanda/batas, dan interpretasi fisik atau praktis setelah persamaan.
8. Pilih diagram ketika hubungan spasial, proses, sistem, mekanisme, atau geometri lebih jelas secara visual. Grafik ilmiah harus memberi konteks variabel/sumbu, satuan bila berlaku, legenda, dan caption atau anotasi yang cukup. Hindari visual dekoratif yang tidak menjelaskan bukti atau hubungan.
9. Tempatkan worked example setelah konsep dan model yang diperlukan diajarkan. Tunjukkan alasan memilih model, asumsi, langkah penalaran, pemeriksaan kewajaran, dan interpretasi hasil; jangan berhenti pada substitusi angka ke rumus.
10. Kaitkan konsep penting dengan aplikasi yang benar-benar relevan untuk bidang dan audiens. Untuk engineering, pertimbangkan instrumentasi, desain, sensor, energi, material, kontrol, imaging, atau aplikasi lain yang sesuai topik; jangan menambahkan aplikasi tempelan.
11. Sisipkan pertanyaan prediksi, diagnostic check, retrieval, atau mini-problem pada titik yang membantu menguji pemahaman. Beri mahasiswa waktu berpikir sebelum menampilkan jawaban; simpan kunci atau panduan respons di speaker notes bila berguna.
12. Gunakan speaker notes untuk nuansa yang tidak perlu tampil di layar: analogi, transisi, pertanyaan pemandu, miskonsepsi, derivasi tambahan, batas klaim, atau cara membahas jawaban. Notes melengkapi slide dan tidak sekadar mengulang teksnya.
13. Jaga hierarki visual, notasi, warna bermakna, ikon, dan gaya diagram konsisten. Kendalikan beban kognitif: hindari menumpuk persamaan, label, visual, serta teks yang semuanya menuntut perhatian sekaligus.
14. Tutup dengan sintesis hubungan antar-konsep dan kemampuan yang kini dapat dilakukan mahasiswa. Gunakan transfer question atau aplikasi baru bila sesuai; jangan berhenti pada daftar ringkasan generik.

## Spesifikasi tiap slide

Untuk setiap slide di peta, catat:

- nomor dan judul yang menyampaikan isi;
- **instructional purpose** dan satu pesan utama;
- prasyarat atau konsep yang diandalkan;
- konten layar yang diperlukan dan rencana menjaga kepadatan;
- rencana visual/bukti, tujuan, dan provenance (**original**, **user-provided**, **reference required**);
- pertanyaan atau aktivitas mahasiswa bila relevan;
- speaker notes: penjelasan, interpretasi, miskonsepsi, dan transisi yang diperlukan;
- estimasi pacing bila durasi sesi diketahui.

Ini adalah spesifikasi kerja bagi pembuat deck dan pengajar, bukan daftar yang harus ditampilkan seluruhnya di slide.

Jika pengguna menyebut template Beamer Academic atau memberi template institusi, petakan slide ke fungsi/layout yang tersedia—misalnya pemisah bagian, teks, teks+figur, rumus, tabel, gambar besar, kesimpulan—tanpa memaksakan semua layout atau komposisi ritmis. Jangan mengubah template atau theme yang sudah ada tanpa alasan. Peta yang siap dapat diteruskan ke `beamer-presentation` untuk source `.tex`/PDF atau skill PPTX yang sesuai untuk deck PowerPoint.

## Validation gate dan review

Sebelum peta/deck dianggap siap diteruskan, periksa:

- setiap slide memiliki satu fungsi instruksional dan pesan utama yang jelas;
- urutan mengikuti dependency konsep dan memberi fondasi sebelum abstraksi atau formalisme;
- kedalaman materi sesuai audiens, learning outcomes, dan durasi;
- konsep dijelaskan sebelum dipadatkan; derivasi terbagi menjadi langkah yang dapat diikuti;
- persamaan dan notasi konsisten dengan sumber yang tersedia, asumsi dinyatakan, dan interpretasi menyusul;
- visual membantu pemahaman, data/figur memiliki konteks cukup, dan provenance/sumber dapat dilacak;
- contoh datang setelah persiapan konsep dan memperlihatkan penalaran serta interpretasi;
- miskonsepsi penting, pertanyaan diagnostik, atau retrieval ditangani bila relevan;
- slide tidak kelebihan teks, persamaan, visual, atau label; hierarki dan notasi konsisten;
- speaker notes membantu pengajar tanpa menduplikasi slide;
- aplikasi relevan, keterbatasan dinyatakan, dan penutup menyintesis kemampuan/relasi konsep.

Pisahkan pemeriksaan pedagogis dari verifikasi kebenaran bidang. Tandai persamaan atau klaim yang belum dapat diperiksa terhadap sumber; jangan menyatakan valid hanya karena tampak masuk akal. Prioritaskan masalah alignment, prasyarat, kebenaran, dan beban kognitif sebelum pemolesan visual.

## Output dan batas

Simpan artifact relevan di folder proyek: `slide-brief.md`, `slide-map.md`, `visual-plan.md`, dan `speaker-notes.md`. Buat hanya yang berguna untuk lingkup kerja, bukan semua file secara otomatis. Satu ide utama per slide; slide mendukung pengajaran dan tidak harus menggantikan bacaan mandiri.

Review alignment tujuan, storyline, pacing, kepadatan informasi, relevansi visual, aksesibilitas, dan notasi. Jika ada agenda/daftar isi, batasi pada level bagian (`1.1`, `1.2`, ...), bukan subbagian. Tampilkan peta sebagai draft; untuk deck panjang, minta pengajar menyetujui pesan dan urutan sebelum ekspansi penuh. Skill ini merancang arsitektur, bukan menghasilkan source `.tex`/`.pptx` atau PDF; teruskan ke skill pembuatan format yang sesuai setelah peta siap.

Jika durasi atau audiens tidak diketahui, tandai pacing/jumlah slide sebagai perkiraan dan nyatakan asumsi. Keluaran minimum: urutan slide dengan satu pesan inti, tujuan/fungsi, bukti atau visual yang diperlukan, dan pacing bila diketahui; speaker notes/visual plan dibuat bila berguna atau diminta.
