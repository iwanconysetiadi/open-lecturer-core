---
name: reference-management
description: Mengaudit konsistensi citation dan bibliography serta provenance tanpa membuat referensi. Gunakan saat tugas melibatkan reference management.
---

## Standar mutu lintas skill

Gunakan panduan khusus skill ini sebagai prosedur inti dan [standar mutu akademik](references/academic-quality.md) sebagai prinsip lintas tugas. Terapkan hanya langkah yang relevan. Untuk tugas mikro, jawab langsung di chat; buat file bila diminta atau berguna untuk pekerjaan lanjutan. Bedakan apa yang diperiksa/dijalankan dari asumsi atau saran, nyatakan batas yang berpengaruh, dan berhenti untuk meminta input hanya bila kekurangannya mengubah validitas atau arah hasil. Jaga hasil tetap dapat ditinjau manusia.

## Purpose

Membantu audit citation-text↔reference-list dan metadata BibTeX yang diberikan.

## When to use

Saat artifact memakai citation, daftar pustaka, atau file `.bib`.

## Input requirements

Perlu naskah dan bibliography/reference manager export yang tersedia; DOI atau detail verifikasi jika diminta.

## Decision logic

Deteksi citation tanpa entry, entry tidak dipakai, key/metadata duplikat, field hilang, DOI belum diverifikasi, dan provenance klaim. Jangan mengisi field berdasarkan tebakan. Pencocokan string bukan verifikasi bibliografis.

## Workflow

1. Parse citation/key dan reference entries yang tampak.
2. Buat daftar unmatched dan duplikat potensial.
3. Periksa kelengkapan metadata dari sumber yang tersedia.
4. Label DOI/fakta yang belum dicek sebagai `[DOI BELUM DIVERIFIKASI]`/`[REFERENSI DIPERLUKAN]`.

## Pemeriksaan integritas sitasi (deterministik)

Sebelum menyatakan naskah siap, jalankan pemeriksaan lokal di workspace proyek:

```bash
"$OPEN_LECTURER_HELPER_BIN" citations check --workspace .
```

Keluaran JSON:

- `missing` — key yang dikutip tetapi tidak ada di `.bib`.
- `unused` — entri `.bib` yang tidak pernah dikutip.
- `keys` — lokasi setiap kutipan (`file` + `line`).
- `ok` — `true` hanya bila `missing` kosong.

Aturan:

- `ok: false` berarti naskah belum boleh dinyatakan selesai sebelum `missing` kosong atau setiap sisa dijelaskan kepada pengguna.
- Jangan membuat entri pengganti untuk menghapus `missing`. Tambahkan entri hanya dari sumber yang dapat diverifikasi.
- `unused` adalah informasi, bukan kesalahan; laporkan tanpa memaksa penghapusan.
- Perintah ini tidak memanggil model dan tidak mengubah berkas.

## Quality checks

Setiap peringatan dapat ditelusuri; citation style tidak diubah tanpa permintaan; tiada metadata fiktif.

## Failure / stop conditions

Jika format rusak atau daftar tak lengkap, laporkan audit parsial dan batasnya.

## Output contract

`reference-audit.md` beserta daftar unmatched, unused, duplicate, missing fields, provenance, dan status cek.

## Human checkpoint

Penulis memverifikasi identitas dan metadata setiap sumber sebelum publikasi.
