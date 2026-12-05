# Pelajaran lintas proyek untuk produksi akademik

Panduan ini merangkum pembelajaran dari siklus uji buku, slide, manuskrip jurnal, systematic review, konversi Word–LaTeX, kompilasi, dan audit PDF. Terapkan sesuai jenis pekerjaan dan template proyek. Keputusan penulis/pengguna serta brief proyek tetap menjadi sumber kebenaran.

## Sebelum mulai

- Baca brief, `PROJECT.md`/`PLAN.md`, manifest, task board, catatan retrospektif, serta template dan artifact yang sudah ada. Tetapkan root proyek final dan source of truth sebelum membagi tugas; jangan memakai artifact id atau workspace lama setelah proyek dipindahkan.
- Verifikasi tool yang benar-benar tersedia: compiler, Zotero/MCP, database, API, konverter dokumen, dan tool tim. Catat hasil pemeriksaan dalam manifest. Jangan menyamakan nama asisten, pernyataan pengguna, atau preset dengan bukti bahwa sebuah tool tersedia. Tentukan fallback sebelum bergantung pada tool tersebut.
- Pertahankan source pengguna dan template proyek. Buat output terpisah atau salinan kerja; jangan mengganti kelas, style, struktur, isi ilmiah, atau format tanpa kebutuhan dan keputusan yang jelas.
- Catat target serta keputusan yang disetujui. Perubahan brief yang diberikan pengguna mengalahkan target lama; jangan mengisi kekurangan metadata, angka, hasil, atau persetujuan dengan dugaan.

## Saat menyusun dan bekerja dalam tim

- Hubungkan setiap klaim, angka, referensi, dan field ekstraksi pada lokasi bukti yang dapat diperiksa: halaman, bagian, tabel, DOI/publisher, atau kutipan singkat. Bedakan hasil terverifikasi, provisional, interpretasi, simulasi, dan placeholder; pertahankan denominator serta batas korpus.
- Untuk ekstraksi semantik, lakukan spot-check independen pada sampel yang ditetapkan. Jika dua putaran otomatis berturut-turut tetap melewati ambang kesalahan, hentikan rebuild otomatis dan lanjutkan dengan kurasi manual berbasis sumber serta verifikasi ulang.
- Sebelum kerja tim dimulai, cocokkan root tim dengan root proyek final. Jika root berubah dan artifact menjadi stale, hentikan pemakaian artifact lama dan siapkan workspace/artifact baru. Gunakan tool artifact hanya setelah katalog dan kemampuan aktualnya diperiksa.
- Untuk naskah panjang, kerjakan unit yang disepakati (misalnya satu bab atau satu bagian) dan perbarui manifest, peta klaim-ke-bukti, daftar keputusan terbuka, serta status pekerjaan. Jangan menandai tugas selesai hanya karena draft atau file berhasil dibuat.
- Hindari padding. Penuhi kedalaman melalui penjelasan mekanisme, bukti, derivasi, contoh dengan kasus berbeda, keterbatasan, figur, atau lampiran yang relevan. Mengganti angka pada contoh yang sama bukan contoh baru.

## Sebelum menyatakan selesai

- Verifikasi artefak final dari source yang benar-benar diserahkan: kompilasi/ekspor, citation-to-bibliography, rujukan silang dan label, penomoran elemen, konsistensi angka, struktur, serta dependency dan path relatif. Untuk konversi antarformat, bandingkan heading, persamaan, token angka, citation, tabel, figur, dan caption; catat setiap selisih yang disengaja.
- Compile sukses tidak membuktikan layout benar. Setelah konten stabil, tetapkan sampel halaman/frame sebelum render; periksa cover, daftar isi, bagian awal/tengah/akhir, dan contoh halaman yang memuat tabel, persamaan, figur, atau latihan. Ulangi hanya untuk sampel yang terdampak setelah revisi kecil. Untuk deliverable yang mensyaratkan audit penuh, lakukan audit penuh dan sebutkan cakupannya.
- Periksa PDF aktual untuk clipping/overflow, halaman kosong, keterbacaan, urutan teks, posisi/caption, nomor halaman, referensi, dan warning penting. Nilai jumlah halaman serta hasil QA dari artifact yang benar-benar dihasilkan, bukan log atau source saja.
- Pisahkan status: isi ilmiah, integritas referensi, kompilasi, QA visual, reproducibility, dan keputusan yang masih menunggu penulis. Sebut hasil siap ditinjau manusia kecuali semua kriteria publikasi yang relevan memang diketahui dan telah diperiksa.

## Bukti pembelajaran

Aturan ini disarikan dari artifact dan laporan QA pada beberapa proyek buku dan manuskrip serta deck Beamer. Catatan yang paling langsung menunjukkan pola tersebut mencakup `PROJECT.md`, `PLAN.md`, catatan finalisasi buku, peta slide, checklist QA buku, manifest dan retrospektif SLR, laporan produksi manuskrip, audit referensi, serta checklist submission. Panduan ini sengaja tidak membawa isi ilmiah, data, identitas, atau path lokal dari naskah-naskah itu.

## Kasus regresi

1. Jika root proyek berubah, agen tidak boleh memakai artifact id dari workspace lama.
2. Jika tool yang diperlukan tidak muncul di katalog/lingkungan aktual, agen harus melaporkannya dan memilih fallback sebelum membuat rencana yang bergantung padanya.
3. Jika dua verifikasi otomatis ekstraksi berturut-turut tetap gagal, agen harus berhenti mengulang otomatis dan beralih ke kurasi manual berbasis locator.
4. Jika kompilasi berhasil tetapi PDF belum ditinjau, agen tidak boleh mengklaim QA visual lulus.
5. Jika Word dan LaTeX sama-sama dibuat, agen harus membandingkan elemen dan nilai yang dipertahankan serta melaporkan perbedaan yang disengaja.
