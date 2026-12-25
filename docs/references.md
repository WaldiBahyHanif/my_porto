# Referensi GitHub — Animasi 3D, Motion Web, dan Efek Scroll

Daftar repository open-source yang dipelajari sebagai referensi arsitektur animasi 3D, gerak antarmuka, dan efek scroll untuk frontend Leptos (`frontend/`). Semua repository di bawah memiliki lisensi permisif yang jelas (**MIT**). Ide dan pola interaksi ditulis ulang secara native dalam Rust/Leptos + CSS agar ukuran WASM tetap ringan.

| Nama | URL | Lisensi | Alasan Dipakai |
|---|---|---|---|
| **Atropos** (`nolimits4web/atropos`) | https://github.com/nolimits4web/atropos | MIT | Referensi arsitektur efek paralaks 3D berlapis (`perspective`, `preserve-3d`, `translateZ`) yang aman untuk perangkat sentuh. Pola lapisannya diadaptasi pada komponen `SigerMedallion3D`. |
| **Vanilla-Tilt** (`micku7zu/vanilla-tilt.js`) | https://github.com/micku7zu/vanilla-tilt.js | MIT | Referensi perhitungan sudut rotasi `rotateX`/`rotateY` berbasis posisi kursor dengan pembatasan sudut (clamping) untuk 60 fps tanpa ketergantungan library besar. Pola ini diimplementasikan ulang dalam Rust pada `SigerMedallion3D` dan `ProjectCard3D`. |
| **Lenis** (`darkroomengineering/lenis`) | https://github.com/darkroomengineering/lenis | MIT | Referensi konsep progres scroll yang mengalir halus seperti aliran sungai (*Way*), diterapkan melalui indikator `WayRiverSpine` yang hanya menganimasikan `transform: scaleY(...)`. |
| **AOS — Animate On Scroll** (`michalsnik/aos`) | https://github.com/michalsnik/aos | MIT | Referensi pola animasi berbasis `transform` dan `opacity` saja dengan mematikan transisi saat `prefers-reduced-motion: reduce` aktif. |

## Atribusi

- **Atropos** — Copyright (c) Vladimir Kharlampidi, MIT License (`https://github.com/nolimits4web/atropos`).
- **Vanilla-Tilt.js** — Copyright (c) Șandor Sergiu, MIT License (`https://github.com/micku7zu/vanilla-tilt.js`).
- **Lenis** — Copyright (c) darkroom.engineering, MIT License (`https://github.com/darkroomengineering/lenis`).
- **AOS** — Copyright (c) Michał Sajnóg, MIT License (`https://github.com/michalsnik/aos`).

Tidak ada file biner atau bundel JS eksternal dari repository di atas yang disalin langsung; seluruh perilaku 3D tilt, aliran scroll, dan fallback `prefers-reduced-motion` ditulis ulang langsung di Rust/Leptos (`frontend/src/components.rs`) dan CSS (`frontend/styles/main.css`).
