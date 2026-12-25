# Tugas Antigravity — Frontend (Pekerjaan A)

Baca dulu `docs/api-contract.md`. Dokumen itu adalah kesepakatan dengan backend dan tidak boleh diubah tanpa persetujuan pemilik proyek.

## Tujuan

Membangun situs portofolio satu halaman dengan **Leptos (Rust, CSR)** yang:
- bertema IT dan budaya Lampung,
- punya animasi 2D dan 3D serta motion web yang terasa hidup,
- tetap ringan dan lancar di HP,
- mendukung tiga pilihan bahasa: Indonesia (`id`), Inggris (`en`), dan Lampung (`lampung`).

## Lokasi kerja

Semua kode frontend ada di folder `frontend/`. Jangan mengubah `api/`, `supabase/`, atau `.github/`.

## Stack

- Leptos (CSR), dibangun dengan **Trunk**. Output build ada di `frontend/dist/`.
- Animasi: CSS dan Web Animations API lebih dulu. Untuk 3D, pilih salah satu dan catat alasannya di `docs/decisions.md`:
  - Three.js lewat interop `wasm-bindgen`, atau
  - animasi 2D atau CSS yang terasa 3D.
- Data: baca `content/projects.json` dan `content/cv.md`. Salin ke `frontend/public/data/` saat build, atau ambil dari Supabase jika sudah tersedia.
- Backend: panggil `/api/chat` dan `/api/pantun` sesuai kontrak. Baca Supabase dengan anon key.

## Tema visual

- Motif kain tapis sebagai pola latar yang bergerak pelan.
- Aksara Lampung sebagai elemen animasi, misalnya huruf yang muncul atau hujan karakter bergaya terminal.
- Palet warna emas dan merah di atas latar gelap, diambil dari referensi kain tapis.
- Scroll dibuat seperti aliran sungai (*way*), sebagai metafora perjalanan.
- Setiap konten budaya diberi penanda `needs_review` di data, supaya bisa dicek penutur asli sebelum rilis.

## Referensi GitHub

1. Cari 3 sampai 5 repository untuk animasi 3D, motion web, dan efek scroll. Jangan memakai semua hasil pencarian.
2. Catat setiap repository di `docs/references.md` dengan kolom: nama, URL, lisensi, dan alasan dipakai.
3. Hanya gunakan kode dari repository yang lisensinya jelas (MIT, Apache-2.0, atau BSD). Cantumkan atribusi di `docs/references.md`.
4. Repository tanpa lisensi tidak boleh disalin. Pelajari idenya, lalu tulis ulang sendiri.

## Skill Antigravity

Pilih skill yang relevan saja, yaitu untuk frontend dan desain, animasi, dan review performa. Jangan menjalankan semua skill sekaligus. Catat skill apa yang dipakai di `docs/decisions.md`.

## Mobile dan aksesibilitas

- Animasikan `transform` dan `opacity` saja, jangan animasi `top`, `left`, atau `width`.
- Di HP, kurangi jumlah partikel dan matikan parallax berat.
- Hormati `prefers-reduced-motion`. Jika aktif, tampilkan versi statis.
- Sediakan fallback statis untuk perangkat yang lemah.
- Teks harus punya kontras yang cukup. Semua gambar harus punya `alt`.

## Target kualitas (usulan awal, bisa diubah)

- Ukuran WASM terkompresi di bawah 1 MB. Gunakan release profile dan `wasm-opt`.
- Skor Lighthouse di atas 90 untuk desktop dan mobile.
- Animasi berjalan lancar (sekitar 60 fps) di HP menengah.
- Tiga bahasa bisa diganti tanpa reload halaman.

## Yang harus dikirim

1. Aplikasi Leptos yang bisa dijalankan dengan `trunk serve` di folder `frontend/`.
2. `docs/references.md` dan `docs/decisions.md`.
3. Ringkasan singkat di akhir: apa yang selesai, apa yang belum, dan apa yang perlu dicek manusia.

## Batasan

- Jangan menulis Serverless Function atau SQL.
- Jangan menyimpan API key di kode.
- Jika perlu mengubah kontrak API, berhenti dan tulis pertanyaannya di `docs/decisions.md`.
