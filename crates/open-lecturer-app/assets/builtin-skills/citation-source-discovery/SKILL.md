---
name: citation-source-discovery
description: Mencari kandidasi referensi untuk tinjauan pustaka atau naskah yang belum memiliki daftar pustaka/klaim belum bersitasi, memakai OpenAlex, Crossref, Semantic Scholar, Google Scholar, PubMed, dan arXiv sebagai indeks penemuan, lalu memverifikasi metadata sebelum diekspor atau disimpan. Use when diminta mencari referensi untuk literature review tanpa referensi, melengkapi sitasi yang hilang, menemukan sumber untuk klaim tertentu, atau mencocokkan topik ke paper dari OpenAlex/Crossref/Google Scholar.
---

# Citation Source Discovery

Tujuan: menemukan **kandidat sumber yang dapat diverifikasi** untuk klaim atau topik dalam tinjauan pustaka yang belum memiliki referensi, bukan membuat daftar pustaka dari ingatan.

## Batasan dulu

- Periksa tool yang benar-benar tersedia di sesi ini: tool web search/fetch, browser, atau Zotero MCP. Jika tidak ada tool web yang berfungsi, katakan demikian dan minta ekspor/daftar kandidat dari pengguna. Jangan berpura-pura mengakses indeks.
- Penemuan sumber â‰  verifikasi penuh. Sebuah kandidat baru boleh disebut "terverifikasi metadata" setelah identifier dan pencocokan diperiksa; isi paper tetap perlu dibaca bila klaimnya spesifik.
- Jangan mengarang penulis, tahun, jurnal, DOI, halaman, atau tautan. Jika suatu field tidak ada di respons API, tulis `[TIDAK ADA DI SUMBER]`.

## Indeks yang dipakai

Jika MCP `scholarly-index` tersedia di sesi ini, gunakan tool `openalex_search`, `crossref_lookup`, `semantic_scholar_search`, `pubmed_search`, dan `arxiv_search` sebagai jalur utama. Web fetch pada endpoint di bawah hanya fallback. Jika tool MCP gagal, misalnya HTTP 429, laporkan dan lanjut ke indeks lain. Catat setiap query dan tanggal akses.

- **OpenAlex** (pencarian topik, metadata, open access):
  `https://api.openalex.org/works?search=<query>&per-page=25&select=id,doi,title,publication_year,authorships,cited_by_count,primary_location,open_access,type`
  Tambahkan `&mailto=<email>` bila pengguna bersedia memberi email (polite pool). Jangan mengarang email.
- **Crossref** (verifikasi DOI dan metadata bibliografis):
  `https://api.crossref.org/works?query.bibliographic=<judul atau kutipan>&rows=20`
  Verifikasi satu DOI dengan `https://api.crossref.org/works/<doi>`.
- **Semantic Scholar** (pelengkap, punya `externalIds` dan jumlah sitasi):
  `https://api.semanticscholar.org/graph/v1/paper/search?query=<query>&fields=title,authors,year,venue,externalIds,abstract,citationCount&limit=20`
  Jika kena pembatasan akses, laporkan dan lanjut ke indeks lain.
- **Google Scholar**: gunakan hanya sebagai penemuan lewat web search, misalnya query `site:scholar.google.com "<frasa>kunci"`. Google Scholar tidak menyediakan API publik resmi; jangan mengabaikan/blokir halaman, dan jangan menyalin data dari halaman yang tidak benar-benar terbuka. Verifikasi setiap hasil lewat Crossref, OpenAlex, atau situs penerbit.
- **PubMed** dan **arXiv** untuk bidang biomedik/fisika/CS: `https://eutils.ncbi.nlm.nih.gov/entrez/eutils/esearch.fcgi?db=pubmed&term=<query>&retmode=json` dan `https://export.arxiv.org/api/query?search_query=all:<query>&max_results=20`.

## Alur kerja

1. **Ekstrak kebutuhan sitasi.** Dari naskah/tinjauan, daftarkan klaim atau topik yang belum memiliki sumber. Tandai klaim yang bersifat umum versus klaim yang memerlukan bukti spesifik.
2. **Susun query.** Buat beberapa variasi: istilah Bahasa Indonesia dan Inggris, sinonim, dan frasa dari judul/abstrak bila sudah ada. Simpan query yang dipakai.
3. **Cari di minimal dua indeks.** Gunakan OpenAlex untuk cakupan luas dan Crossref/Semantic Scholar untuk verifikasi identifier. Untuk Google Scholar, catat bahwa hasil bersifat penemuan awal.
4. **Saring kandidat.** Prioritaskan kecocokan dengan klaim, jenis publikasi (jurnal/proceeding vs blog), tahun, dan relevansi abstrak. Jangan memilih hanya karena jumlah sitasi tertinggi.
5. **Verifikasi metadata.** Cocokkan judul, penulis, tahun, venue, dan DOI minimal pada dua sumber yang dapat dibaca. Periksa apakah DOI mengarah ke entri yang sama, bukan hanya kemiripan string.
6. **Petakan klaim ke sumber.** Buat tabel: `Klaim | Kandidat sumber | Identifier (DOI/OpenAlex ID) | Status verifikasi | Tingkat keyakinan | Catatan`. Tandai kandidat yang baru sebatas penemuan.
7. **Siapkan keluaran sitasi.** Ekspor BibTeX/CSL hanya dari metadata yang terverifikasi, dengan citation key yang konsisten. Jika format diminta, ikuti gaya yang diminta pengguna; jangan mengubah field tanpa alasan.
8. **Tutup dengan batasan.** Sebutkan indeks yang gagal diakses, klaim yang masih tanpa sumber, dan perlunya pembacaan full text sebelum klaim dianggap didukung.

## Aturan Zotero

- Zotero tetap pengelola sitasi. Secara default **baca saja**. Tambah item, tag, atau collection hanya dengan izin eksplisit pengguna.
- Jika diizinkan, gunakan tool Zotero untuk menambah item dari DOI terverifikasi dan cek duplikat sebelum menyimpan. Jangan mengimpor kandidat yang belum diverifikasi.
- Jika MCP Zotero tidak terhubung, berikan BibTeX/CSL di chat atau file dan katakan bahwa penyimpanan ke Zotero belum dilakukan.

## Pengaman

- Setelah daftar sitasi terbentuk, jalankan audit `reference-management` dan, bila relevan, `citations check` untuk menemukan kutipan tanpa entri.
- Pisahkan "ditemukan di indeks", "metadata terverifikasi", dan "isi paper sudah dibaca". Jangan menyatukan ketiganya dalam satu klaim.
- Jika pengguna meminta sitasi untuk klaim yang tidak dapat ditemukan di indeks mana pun, katakan demikian; jangan mengisi celah dengan kutipan terkenal yang tidak diverifikasi.
