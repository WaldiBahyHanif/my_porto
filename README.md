# my_porto

Portofolio IT dengan tema budaya Lampung.

Struktur:
- frontend/ : aplikasi Leptos (Antigravity)
- api/ : Vercel Serverless Function (Codex)
- supabase/ : migrasi dan RLS (Codex)
- content/ : CV, daftar proyek, dan foto (kamu)
- docs/ : kontrak API dan spesifikasi tugas
- .github/workflows/ : pipeline deploy (Codex)

Spesifikasi lengkap ada di docs/.

## Setup backend

Gunakan Node 24 dan npm. Jalankan `npm ci`, `npm run check` dan `npm test` dari root.
Tes menggunakan PostgreSQL lokal (PGlite) dan respons HTTP simulasi. Tidak perlu kredensial.
Lihat [kontrak HTTP](docs/api-contract.md) dan [keputusan backend](docs/decisions.md).

1. Buat proyek Supabase Free khusus portofolio. Di SQL Editor, jalankan [migrasi](supabase/migrations/202612250001_portfolio.sql) sekali.
2. Ganti proyek contoh di `content/projects.json` dengan proyek asli, gunakan ID unik dan set `needs_review` ke false setelah verifikasi. Lengkapi daftar di bawah `## Keahlian` pada `content/cv.md` dengan bullet bertanda minus, pisahkan keahlian dengan koma. Jalankan `npm run seed`, periksa lalu jalankan [seed.sql](supabase/seed.sql) di SQL Editor. Seed tidak menghapus data lama. Hapus contoh lama melalui dashboard jika pernah dimuat.
3. Unggah aset publik melalui dashboard Storage sebagai pemilik ke `portfolio-assets`. Gunakan path relatif di `image_path`. Untuk guestbook dan kontak gunakan insert tanpa meminta baris kembali.
4. Buat API key Google AI Studio pada proyek tanpa billing. Cek kuota model di akun sendiri. Jangan masukkan data sensitif dalam percakapan.
5. Siapkan proyek Vercel Hobby personal, root repository, preset Other, Node 24. Isi variabel Production di Settings. Gunakan CLI dari Actions sebagai jalur deploy dan hindari deploy Git otomatis yang melewati build Trunk.

| Variabel Vercel | Kegunaan |
| --- | --- |
| `GEMINI_API_KEY` | Kunci server Google AI Studio |
| `GEMINI_MODEL` | Opsional, default di dokumen keputusan |
| `SUPABASE_URL` | URL proyek |
| `SUPABASE_ANON_KEY` | JWT anon untuk membaca data publik |
| `SUPABASE_SERVICE_ROLE_KEY` | JWT service role khusus RPC kuota di API |
| `RATE_LIMIT_SALT` | Rahasia acak tetap, buat dari minimal 32 byte acak |

## Deploy

Di GitHub Settings → Secrets and variables → Actions tambahkan Secrets
`VERCEL_TOKEN`, `VERCEL_ORG_ID`, `VERCEL_PROJECT_ID` dari akun dan proyek Vercel.
Tambahkan **Variables** `SUPABASE_URL` dan `SUPABASE_ANON_KEY` untuk build frontend.
Hanya dua variabel publik ini yang boleh masuk WASM. Jangan commit file .env.

Setelah frontend berisi aplikasi Trunk dengan Cargo.toml dan index.html, push ke
`main` atau jalankan Deploy portfolio dari branch tersebut. Workflow menyalin
`frontend/dist` ke `public/` dan Vercel membangun fungsi Node dari `api/`.
Periksa halaman utama dan kedua POST sesuai contoh kontrak. Uji juga URL aset publik,
penolakan upload dengan anon key, dan respons 429 pada permintaan valid ke-11
dari IP yang sama dalam 10 menit. Tetap gunakan kuota gratis GitHub Actions.
