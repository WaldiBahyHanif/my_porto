# Kontrak API — Portofolio IT x Lampung

Dokumen ini adalah kesepakatan antara **frontend (Leptos, dikerjakan Antigravity)** dan **backend (Vercel Serverless Function + Supabase, dikerjakan Codex)**. Jika ada perubahan endpoint, ubah dokumen ini dulu sebelum mengubah kode.

## Prinsip

- Semua panggilan ke Gemini API hanya terjadi di server (folder `api/`). Key `GEMINI_API_KEY` tidak boleh ada di frontend atau di repository.
- Frontend hanya memakai **Supabase anon key**. `SUPABASE_SERVICE_ROLE_KEY` hanya dipakai di `api/`, dan hanya jika benar-benar perlu.
- Semua respons JSON, dengan header `Content-Type: application/json`.
- Semua endpoint wajib menangani error dengan format yang sama (lihat bagian Error).

## Endpoint

### POST `/api/chat` — asisten "Tanya Saya"

Menjawab pertanyaan pengunjung tentang pengalaman dan proyek pemilik portofolio.

Request:
```json
{
  "message": "Apa proyek terbaru kamu?",
  "lang": "id",
  "history": [
    { "role": "user", "content": "Halo" },
    { "role": "assistant", "content": "Halo! Ada yang bisa saya bantu?" }
  ]
}
```

- `message` (string, wajib, maks 500 karakter)
- `lang` (string, wajib): `"id"`, `"en"`, atau `"lampung"`
- `history` (array, opsional, maks 10 item terakhir)

Response 200:
```json
{
  "reply": "Proyek terbaru saya adalah ...",
  "lang": "id"
}
```

Aturan:
- Konteks jawaban diambil dari tabel `projects` dan `skills` di Supabase. Model tidak boleh mengarang proyek yang tidak ada di data.
- Jika pertanyaan di luar topik portofolio, jawab singkat dan arahkan kembali ke topik portofolio.

### POST `/api/pantun` — generator pantun gaya Lampung (easter egg)

Request:
```json
{
  "topic": "ulang tahun",
  "lang": "lampung"
}
```

- `topic` (string, wajib, maks 60 karakter)
- `lang` (string, wajib): `"id"`, `"en"`, atau `"lampung"`

Response 200:
```json
{
  "pantun": ["baris 1", "baris 2", "baris 3", "baris 4"],
  "needs_review": true
}
```

- `needs_review` selalu `true` untuk bahasa Lampung, karena hasilnya harus dicek penutur asli.

## Rate limit

- Berlaku untuk `/api/chat` dan `/api/pantun`.
- Batas: **10 request per 10 menit per IP**. IP disimpan dalam bentuk hash, tidak disimpan mentah.
- Penyimpanan: tabel `rate_limits` di Supabase. Tidak memakai memori fungsi, karena serverless tidak menjaga state antar request.
- Jika melewati batas, balas HTTP 429.

## Error

Semua error memakai format ini:
```json
{
  "error": {
    "code": "RATE_LIMITED",
    "message": "Terlalu banyak permintaan. Coba lagi dalam beberapa menit."
  }
}
```

| HTTP | code | Arti |
|---|---|---|
| 400 | `BAD_REQUEST` | Body tidak valid atau field wajib kosong |
| 405 | `METHOD_NOT_ALLOWED` | Selain POST |
| 429 | `RATE_LIMITED` | Melewati batas rate limit |
| 502 | `UPSTREAM_ERROR` | Gemini API gagal atau tidak tersedia |
| 500 | `INTERNAL_ERROR` | Error lain di server |

## Supabase (dibaca dari frontend)

- `projects`: data proyek, dibaca publik.
- `skills`: data keahlian, dibaca publik.
- `guestbook`: pengunjung boleh insert, tidak boleh update atau delete.
- `contact_messages`: pengunjung boleh insert, tidak boleh membaca.

Detail skema dan RLS ada di `supabase/` dan dikerjakan oleh Codex.

## Environment variable

| Nama | Tempat | Dipakai oleh |
|---|---|---|
| `GEMINI_API_KEY` | Vercel (server) | `api/` |
| `GEMINI_MODEL` | Vercel (server) | `api/`, default ditentukan Codex |
| `SUPABASE_URL` | Vercel dan frontend | keduanya |
| `SUPABASE_ANON_KEY` | Vercel dan frontend | keduanya |
| `SUPABASE_SERVICE_ROLE_KEY` | Vercel (server) saja | `api/` |
| `VERCEL_TOKEN`, `VERCEL_ORG_ID`, `VERCEL_PROJECT_ID` | GitHub Secrets | GitHub Actions |
