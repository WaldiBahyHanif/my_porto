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

## Pilihan 3D: CSS 3D Transforms + Rust/Leptos Interop (bukan Three.js)

- **Keputusan**: Menggunakan **CSS 3D Transforms** (`perspective`, `transform-style: preserve-3d`, `rotateX`, `rotateY`, `translateZ`) yang digerakkan sinyal reaktif Leptos (`web-sys` mouse events) untuk `SigerMedallion3D` dan `ProjectCard3D`, serta SVG + animasi CSS (`transform` & `opacity` saja) untuk motif Kain Tapis, hujan Aksara Lampung, dan aliran sungai *Way*.
- **Alasan**:
  1. Menjaga ukuran bundel WASM terkompresi jauh di bawah target 1 MB (bundel Three.js menambah ~600 KB JS dan konteks WebGL).
  2. Menghindari kompilasi shader WebGL dan konsumsi baterai berlebih di HP menengah sehingga animasi tetap ~60 fps.
  3. Fallback statis untuk `prefers-reduced-motion: reduce`, layar sentuh kecil (`(max-width: 480px) and (pointer: coarse)`), serta tombol manual *Mode Gerak Ringan* berjalan langsung tanpa overhead GPU.

## Skill Antigravity yang Dipakai

Hanya skill yang relevan dengan desain dan antarmuka frontend yang digunakan:
- `frontend-design`: Dipakai untuk menyusun identitas visual khas Lampung (*Kain Tapis* obsidian-emas-merah, pasangan tipografi `Cinzel` + `Plus Jakarta Sans` + `JetBrains Mono`, struktur aliran sungai *Way*, dan salinan teks yang jelas).

Skill lain yang tidak relevan (seperti framework React/Next.js atau database backend) sengaja tidak dijalankan.

## Konten Budaya & `needs_review`

- Seluruh salinan antarmuka bahasa Lampung (`Lang::Lampung`), aksara Lampung (`AKSARA_LAMPUNG`), filosofi motto footer, serta output `/api/pantun` ditandai `needs_review` agar diverifikasi oleh penutur asli Lampung sebelum rilis final.
- Data awal `content/projects.json` dan `content/cv.md` disalin ke `frontend/public/data/` dan juga di-embed saat compile-time untuk First Contentful Paint cepat; saat `SUPABASE_URL` dan `SUPABASE_ANON_KEY` tersedia saat build, frontend otomatis mengambil data live dari Supabase (`projects` dan `skills`) dan mengaktifkan formulir `guestbook` serta `contact_messages` dengan `Prefer: return=minimal`.

## Catatan Infrastruktur & CLI

- Tidak ada perubahan pada `api/`, `supabase/`, atau kontrak di `docs/api-contract.md`.

