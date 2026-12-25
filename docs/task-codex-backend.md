# Tugas Codex — Backend, AI, dan Deploy (Pekerjaan B)

Baca dulu `docs/api-contract.md`. Dokumen itu adalah kesepakatan dengan frontend dan tidak boleh diubah tanpa persetujuan pemilik proyek.

## Tujuan

Menyiapkan backend yang sepenuhnya gratis, yaitu:
- Vercel Serverless Function untuk asisten "Tanya Saya" dan generator pantun, memanggil **Gemini API** (free tier),
- Supabase paket gratis untuk database, Storage, dan rate limit,
- pipeline GitHub Actions yang membangun frontend Leptos dan men-deploy ke Vercel Hobby.

## Lokasi kerja

- `api/`: Serverless Function (`api/chat.ts`, `api/pantun.ts`, dan helper bersama).
- `supabase/`: migrasi SQL, RLS, dan seed data.
- `.github/workflows/deploy.yml`: pipeline deploy.
- `vercel.json` di root: konfigurasi output dan routing.
- Jangan mengubah `frontend/` kecuali untuk memperbaiki path build.

## 1. Serverless Function (folder `api/`)

- Gunakan runtime Node (TypeScript) di Vercel.
- Panggil Gemini API dengan `GEMINI_API_KEY` dari environment variable.
- Model Gemini: baca dari `GEMINI_MODEL`. Sebelum menulis default, cek di dokumentasi resmi Google model Flash atau Flash-Lite yang masih tersedia di free tier, lalu tulis hasil pengecekan di `docs/decisions.md`.
- Ikuti format request dan response di `docs/api-contract.md` persis.
- Validasi input: panjang pesan, bahasa, dan `history`.
- Untuk `/api/chat`, ambil konteks dari tabel `projects` dan `skills` di Supabase. Model hanya boleh menjawab dari data itu.
- Untuk `/api/pantun`, `needs_review` selalu `true` jika bahasa `lampung`.
- Semua error memakai format di kontrak.

## 2. Rate limit

- Simpan di tabel `rate_limits` di Supabase: `ip_hash`, `window_start`, `count`.
- Batas: 10 request per 10 menit per IP.
- Hash IP sebelum disimpan, dengan salt dari environment variable.
- Hapus baris lama secara berkala, atau cukup filter berdasarkan waktu.

## 3. Supabase (folder `supabase/`)

Buat migrasi untuk tabel berikut:

- `projects`: `id`, `title`, `summary`, `tags`, `image_path`, `year`, `needs_review`, `created_at`.
- `skills`: `id`, `name`, `level`, `category`.
- `guestbook`: `id`, `name`, `message`, `created_at`.
- `contact_messages`: `id`, `name`, `email`, `message`, `created_at`.
- `rate_limits`: `ip_hash`, `window_start`, `count`.

RLS yang wajib:
- `projects` dan `skills`: `select` untuk publik. Tidak ada insert, update, atau delete untuk publik.
- `guestbook`: `insert` untuk publik. Tidak ada `select` untuk publik, tidak ada update atau delete.
- `contact_messages`: `insert` untuk publik. Tidak ada `select` untuk publik.
- `rate_limits`: tidak dapat diakses publik sama sekali. Hanya diakses dari `api/` dengan service role.

Storage:
- Bucket `portfolio-assets`, dengan akses baca publik. Upload hanya dilakukan oleh pemilik proyek, bukan pengunjung.

Seed data:
- Isi `projects` dan `skills` dari `content/projects.json` dan `content/cv.md`. Jika format `content/` belum lengkap, tulis catatan di `docs/decisions.md`.

## 4. Pipeline deploy (GitHub Actions)

Alur di `.github/workflows/deploy.yml`:
1. Pasang Rust dan target `wasm32-unknown-unknown`.
2. Unduh Trunk versi tetap (pin versi), jangan memakai `latest`.
3. Jalankan `trunk build --release` di folder `frontend/`.
4. Salin hasil ke output yang dibaca Vercel sesuai `vercel.json`.
5. Deploy ke Vercel dengan Vercel CLI, memakai secret `VERCEL_TOKEN`, `VERCEL_ORG_ID`, dan `VERCEL_PROJECT_ID`.
6. Cache target Rust dan Trunk agar build berikutnya lebih cepat.

Vercel:
- Environment variable `GEMINI_API_KEY`, `GEMINI_MODEL`, `SUPABASE_URL`, `SUPABASE_ANON_KEY`, dan `SUPABASE_SERVICE_ROLE_KEY` diisi di dashboard Vercel, bukan di repository.
- Tulis di `README.md` daftar environment variable yang harus diisi, tanpa nilai aslinya.

## 5. Keamanan dan batasan

- Jangan pernah menaruh key di kode atau di file yang di-commit.
- `.env` masuk ke `.gitignore`.
- Jangan mengaktifkan billing di Google Cloud atau Supabase. Jika ada fitur yang hanya tersedia di paket berbayar, catat di `docs/decisions.md` dan berhenti.
- Semua layanan harus tetap di paket gratis.

## Yang harus dikirim

1. Folder `api/`, `supabase/`, dan workflow GitHub Actions yang bisa dijalankan.
2. `vercel.json`, `.gitignore`, dan `README.md` dengan langkah setup.
3. `docs/decisions.md` yang berisi model Gemini yang dipakai, keputusan rate limit, dan hal yang perlu dicek manusia.
4. Ringkasan singkat di akhir: apa yang selesai, apa yang belum, dan langkah manual yang harus dilakukan pemilik proyek.

## Batasan

- Jangan menulis kode frontend Leptos.
- Jika kontrak API perlu diubah, berhenti dan tulis pertanyaannya di `docs/decisions.md`.
