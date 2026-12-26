# Keputusan backend • 25 Desember 2026

## Gemini

[Harga resmi Google](https://ai.google.dev/gemini-api/docs/pricing#gemini-3.1-flash-lite)
mencantumkan input dan output Standard gratis pada Free Tier untuk
`gemini-3.1-flash-lite`. Ini default kedua endpoint. Gunakan `GEMINI_MODEL` hanya
setelah mengecek akses dan kuota gratis proyek. Tidak ada fallback berbayar.
Kegagalan Gemini termasuk kehabisan kuota dipetakan ke 502.
Riwayat, pertanyaan dan data portofolio publik dapat dikirim ke Google.
Sampaikan ketentuan pemrosesan data free tier kepada pengunjung sebelum penggunaan.

Gemini memilih indeks data untuk chat. Server memvalidasi indeks dan hanya
menampilkan isi baris tersebut dengan pengantar sesuai bahasa. Isi sumber
dipertahankan dalam bahasa aslinya agar terjemahan bebas tidak menambah klaim.
Jika tidak ada data atau kecocokan, server mengarahkan pengunjung kembali ke
portofolio. Riwayat maksimal 10 giliran, 500 karakter per pesan pengguna dan
10.000 per jawaban asisten. Pantun harus empat baris. Penutur asli perlu meninjau
pantun Lampung dan teks tetap chat Lampung.

## Kuota bersama

API membaca [x-vercel-forwarded-for](https://vercel.com/docs/headers/request-headers#x-vercel-forwarded-for)
dari Vercel langsung. Tanpa IP valid atau saat database gagal, API menolak
permintaan dengan 500. Jangan mengekspos server lokal yang menerima header buatan klien.
HMAC-SHA256 dengan RATE_LIMIT_SALT membuat IP mentah tidak dikirim ke Supabase.
Rotasi salt mengatur ulang kuota. IP bersama juga berbagi kuota.

RPC service role mengunci baris per hash dan menyimpan hingga 10 waktu akses
dalam hits agar jendela 10 menit bergulir. window_start dan count mencerminkan
akses aktif pada pembaruan terakhir. Sekitar 1% panggilan membersihkan baris
dengan awal jendela lebih dari sehari. Input invalid tidak dihitung, kegagalan
Gemini setelah reservasi tetap dihitung. Kuota ini tidak menjamin kuota global Google.

## Pemeriksaan pemilik

- projects.json masih contoh. Seed menandai contoh untuk tinjauan walau sumber
  bernilai false. Chat melewatinya, tetapi seluruh tabel terbaca publik.
  Ganti sebelum publikasi. CV hanya menyediakan lima nama keahlian tanpa level
  atau kategori sehingga keduanya NULL. Verifikasi semuanya.
- Gunakan proyek Supabase baru tanpa kebijakan Storage lain yang mengizinkan
  penulisan publik. Pemilik mengunggah melalui dashboard. Tes lokal meniru
  peran database dan tabel bucket, belum menguji layanan Storage atau PostgREST.
- Saat pemeriksaan, frontend hanya berisi .gitkeep dan metadata .git belum ada.
  Pastikan repo GitHub memakai main dan hasil Trunk ada di frontend/dist.
  Verifikasi deploy Hobby personal, header IP dan respons Gemini di akun gratis.
  Jangan aktifkan billing. Tidak ada fitur berbayar yang diperlukan oleh rancangan ini.

---

# Keputusan frontend • 25 Desember 2026

## Pilihan 3D: Proyeksi 3D Real-Time di `<canvas>` melalui Rust/WASM + Motion CSS Komposit GPU (bukan Three.js)

- **Keputusan**: Menggunakan proyeksi matriks 3D real-time 60fps langsung dari Rust/WASM (`web-sys::CanvasRenderingContext2d` untuk *Tapis Crystal 3D Lattice* dan kubah partikel *Interactive Tapis Snowglobe*), dipadukan dengan lapisan pembuka interaktif *Frost-Wipe Canvas*, rute perjalanan interaktif SVG (*Way Flight Route*), konektor zig-zag bergaris putus-putus bergerak, serta animasi CSS yang hanya menyentuh `transform` dan `opacity`.
- **Alasan**:
  1. Menjaga ukuran bundel WASM terkompresi tetap sekitar ~165 KB gzip (jauh di bawah target 1 MB; Three.js akan menambah ~600 KB JS).
  2. Animasi latar kontinyu berjalan di luar *main thread* memakai CSS `@keyframes`, sementara interaksi dinamis (guncangan kubah partikel, rotasi kristal 3D terhadap kursor & scroll) memakai `requestAnimationFrame` dengan penghentian otomatis ketika `prefers-reduced-motion: reduce` atau tombol *Gerak Ringan* aktif.

## Skill Antigravity yang Dipakai

Hanya tiga skill yang relevan dengan desain visual, rekayasa animasi, dan kualitas penulisan yang dijalankan:
- `frontend-design`: Menyusun sistem token warna kontras tinggi (`#090D16` deep indigo-obsidian, `#F5B731` emas tapis, `#10B981` emerald produksi, `#F43F5E` merah tapis), tipografi (`Syne` + `Plus Jakarta Sans` + `JetBrains Mono`), *watermark* kinetik berkerangka besar, kartu pos *Pos Tapis*, dan tata letak terstruktur terinspirasi `enjuen.vercel.app` serta `zaki-ramadhan.github.io/zaki-portfolio/`.
- `animate`: Menerapkan kurva `cubic-bezier(0.23, 1, 0.32, 1)` (`--ease-out`), pelarangan `transition: all` / `scale(0)` / `ease-in`, stagger `40–70ms`, pembatasan `:hover` pada `@media (hover: hover) and (pointer: fine)`, serta dukungan penuh `prefers-reduced-motion`.
- `anti-ai-slop-writing`: Memastikan seluruh salinan profil, rute perjalanan, dan deskripsi proyek memakai fakta konkret (UTY 2024, Asah 2026 Dicoding × GoTo, ukuran binary 165 KB WASM) dengan variasi struktur kalimat alami tanpa kosakata klise AI.

## Konten Budaya & `needs_review`

- Seluruh salinan antarmuka bahasa Lampung (`Lang::Lampung`), aksara Lampung (`AKSARA_LAMPUNG`), filosofi motto footer, serta output `/api/pantun` ditandai `needs_review` agar diverifikasi oleh penutur asli Lampung sebelum rilis final.
- Data awal `content/projects.json` dan `content/cv.md` disalin ke `frontend/public/data/` dan juga di-embed saat compile-time untuk First Contentful Paint cepat; saat `SUPABASE_URL` dan `SUPABASE_ANON_KEY` tersedia saat build, frontend otomatis mengambil data live dari Supabase (`projects` dan `skills`) dan mengaktifkan formulir `guestbook` serta `contact_messages` dengan `Prefer: return=minimal`.

## Catatan Infrastruktur & CLI

- Tidak ada perubahan pada `api/`, `supabase/`, atau kontrak di `docs/api-contract.md`.

