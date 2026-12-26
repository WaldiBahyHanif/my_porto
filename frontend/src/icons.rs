use leptos::prelude::*;

/// Crisp inline SVG icons for social actions, theme toggle, tech stack, and vibrant colorful project artworks.
pub fn social_icon(kind: &'static str) -> impl IntoView {
    match kind {
        "github" => view! {
            <svg viewBox="0 0 24 24" width="19" height="19" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M15 22v-4a4.8 4.8 0 0 0-1-3.5c3 0 6-2 6-5.5.08-1.25-.27-2.48-1-3.5.28-1.15.28-2.35 0-3.5 0 0-1 0-3 1.5-2.64-.5-5.36-.5-8 0C6 2 5 2 5 2c-.3 1.15-.3 2.35 0 3.5A5.403 5.403 0 0 0 4 9c0 3.5 3 5.5 6 5.5-.39.49-.68 1.05-.85 1.65-.17.6-.22 1.23-.15 1.85v4" />
                <path d="M9 18c-4.51 2-5-2-7-2" />
            </svg>
        }.into_any(),
        "linkedin" => view! {
            <svg viewBox="0 0 24 24" width="19" height="19" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M16 8a6 6 0 0 1 6 6v7h-4v-7a2 2 0 0 0-2-2 2 2 0 0 0-2 2v7h-4v-7a6 6 0 0 1 6-6z" />
                <rect width="4" height="12" x="2" y="9" />
                <circle cx="4" cy="4" r="2" />
            </svg>
        }.into_any(),
        "mail" => view! {
            <svg viewBox="0 0 24 24" width="19" height="19" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect width="20" height="16" x="2" y="4" rx="2" />
                <path d="m22 7-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 7" />
            </svg>
        }.into_any(),
        "send" => view! {
            <svg viewBox="0 0 24 24" width="17" height="17" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="m22 2-7 20-4-9-9-4Z" />
                <path d="M22 2 11 13" />
            </svg>
        }.into_any(),
        "spark" => view! {
            <svg viewBox="0 0 24 24" width="17" height="17" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="m12 3-1.9 5.8a2 2 0 0 1-1.3 1.3L3 12l5.8 1.9a2 2 0 0 1 1.3 1.3L12 21l1.9-5.8a2 2 0 0 1 1.3-1.3L21 12l-5.8-1.9a2 2 0 0 1-1.3-1.3Z" />
            </svg>
        }.into_any(),
        "sun" => view! {
            <svg viewBox="0 0 24 24" width="17" height="17" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <circle cx="12" cy="12" r="4" />
                <path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41" />
            </svg>
        }.into_any(),
        "moon" => view! {
            <svg viewBox="0 0 24 24" width="17" height="17" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z" />
            </svg>
        }.into_any(),
        "brain" => view! {
            <svg viewBox="0 0 24 24" width="21" height="21" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M9.5 2A2.5 2.5 0 0 1 12 4.5v15a2.5 2.5 0 0 1-4.96.44 2.5 2.5 0 0 1-2.96-3.08 3 3 0 0 1-.34-5.58 2.5 2.5 0 0 1 1.32-4.24 2.5 2.5 0 0 1 4.44-5.04Z" />
                <path d="M14.5 2A2.5 2.5 0 0 0 12 4.5v15a2.5 2.5 0 0 0 4.96.44 2.5 2.5 0 0 0 2.96-3.08 3 3 0 0 0 .34-5.58 2.5 2.5 0 0 0-1.32-4.24 2.5 2.5 0 0 0-4.44-5.04Z" />
            </svg>
        }.into_any(),
        "eye" => view! {
            <svg viewBox="0 0 24 24" width="21" height="21" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0" />
                <circle cx="12" cy="12" r="3" />
            </svg>
        }.into_any(),
        "server" => view! {
            <svg viewBox="0 0 24 24" width="21" height="21" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect width="20" height="8" x="2" y="2" rx="2" ry="2" />
                <rect width="20" height="8" x="2" y="14" rx="2" ry="2" />
                <line x1="6" x2="6.01" y1="6" y2="6" />
                <line x1="6" x2="6.01" y1="18" y2="18" />
            </svg>
        }.into_any(),
        "cpu" => view! {
            <svg viewBox="0 0 24 24" width="21" height="21" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect width="16" height="16" x="4" y="4" rx="2" />
                <rect width="6" height="6" x="9" y="9" rx="1" />
                <path d="M15 2v2M15 20v2M2 15h2M2 9h2M20 15h2M20 9h2M9 2v2M9 20v2" />
            </svg>
        }.into_any(),
        "arrow-up" => view! {
            <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="m18 15-6-6-6 6" />
            </svg>
        }.into_any(),
        _ => view! {
            <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                <circle cx="12" cy="12" r="9" />
            </svg>
        }.into_any(),
    }
}

pub fn skill_icon(name: &str) -> (&'static str, AnyView) {
    let lower = name.to_lowercase();
    if lower.contains("python") {
        ("tone-amber", view! {
            <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M12 2c-4 0-4 2-4 4v2h4v1H6c-2.5 0-4 1.8-4 4.5S3.5 18 6 18h2v-2.5c0-2 1.5-3.5 3.5-3.5h5c1.5 0 2.5-1 2.5-2.5V6c0-2-1.5-4-7-4Z" />
                <path d="M12 22c4 0 4-2 4-4v-2h-4v-1h6c2.5 0 4-1.8 4-4.5S20.5 6 18 6h-2v2.5c0 2-1.5 3.5-3.5 3.5h-5C6 12 5 13 5 14.5V18c0 2 1.5 4 7 4Z" />
            </svg>
        }.into_any())
    } else if lower.contains("tensor") || lower.contains("deep") || lower.contains("scikit") {
        ("tone-violet", view! {
            <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <circle cx="6" cy="6" r="2.5" />
                <circle cx="18" cy="6" r="2.5" />
                <circle cx="12" cy="12" r="2.5" />
                <circle cx="6" cy="18" r="2.5" />
                <circle cx="18" cy="18" r="2.5" />
                <path d="m8 7.5 2.2 2.8M16 7.5l-2.2 2.8M8 16.5l2.2-2.8M16 16.5l-2.2-2.8" />
            </svg>
        }.into_any())
    } else if lower.contains("vision") {
        ("tone-rose", view! {
            <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M3 7V5a2 2 0 0 1 2-2h2M17 3h2a2 2 0 0 1 2 2v2M21 17v2a2 2 0 0 1-2 2h-2M7 21H5a2 2 0 0 1-2-2v-2" />
                <circle cx="12" cy="12" r="3.5" />
            </svg>
        }.into_any())
    } else if lower.contains("sql") || lower.contains("supabase") {
        ("tone-emerald", view! {
            <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <ellipse cx="12" cy="5" rx="8" ry="3" />
                <path d="M4 5v14c0 1.66 3.58 3 8 3s8-1.34 8-3V5" />
                <path d="M4 12c0 1.66 3.58 3 8 3s8-1.34 8-3" />
            </svg>
        }.into_any())
    } else if lower.contains("rust") || lower.contains("leptos") || lower.contains("webassembly") {
        ("tone-cyan", view! {
            <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <polygon points="12 2 21 7 21 17 12 22 3 17 3 7 12 2" />
                <polygon points="12 7 17 9.8 17 14.2 12 17 7 14.2 7 9.8 12 7" />
            </svg>
        }.into_any())
    } else if lower.contains("aws") || lower.contains("cloud") {
        ("tone-sky", view! {
            <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M17.5 19H9a7 7 0 1 1 6.71-9h1.79a4.5 4.5 0 1 1 0 9Z" />
            </svg>
        }.into_any())
    } else if lower.contains("network") {
        ("tone-indigo", view! {
            <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect x="9" y="2" width="6" height="5" rx="1" />
                <rect x="2" y="17" width="6" height="5" rx="1" />
                <rect x="16" y="17" width="6" height="5" rx="1" />
                <path d="M12 7v5M5 17v-3a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v3" />
            </svg>
        }.into_any())
    } else {
        ("tone-rose", view! {
            <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <polyline points="16 18 22 12 16 6" />
                <polyline points="8 6 2 12 8 18" />
                <line x1="14" y1="4" x2="10" y2="20" />
            </svg>
        }.into_any())
    }
}

/// Lush, colorful gradient glass SVG cover illustration for each project card.
pub fn project_schematic(id: &str) -> impl IntoView {
    if id.contains("umkm") {
        view! {
            <svg class="proj-art-svg" viewBox="0 0 420 170" role="img" aria-label="Ilustrasi AI Menu Recommender & Chatbot UMKM">
                <defs>
                    <linearGradient id="auroraUmkm" x1="0" y1="0" x2="1" y2="1">
                        <stop offset="0%" stop-color="#6366F1" />
                        <stop offset="50%" stop-color="#EC4899" />
                        <stop offset="100%" stop-color="#F59E0B" />
                    </linearGradient>
                </defs>
                <rect width="420" height="170" rx="16" fill="url(#auroraUmkm)" opacity="0.9" />
                <circle cx="65" cy="36" r="64" fill="#38BDF8" opacity="0.35" />
                <circle cx="360" cy="140" r="76" fill="#FDE047" opacity="0.28" />

                <rect x="26" y="48" width="96" height="72" rx="14" fill="rgba(15, 23, 42, 0.72)" stroke="rgba(255,255,255,0.45)" />
                <text x="74" y="79" text-anchor="middle" fill="#FFFFFF" font-size="11" font-weight="600" font-family="Plus Jakarta Sans, sans-serif">"Chat UMKM"</text>
                <text x="74" y="98" text-anchor="middle" fill="#7DD3FC" font-size="9.5" font-family="JetBrains Mono, monospace">"User Intent"</text>

                <path d="M122 84 C140 84, 144 84, 160 84" stroke="#FFFFFF" stroke-width="2.2" stroke-dasharray="4 4" />

                <rect x="160" y="34" width="106" height="100" rx="16" fill="rgba(15, 23, 42, 0.8)" stroke="rgba(255,255,255,0.65)" stroke-width="1.5" />
                <text x="213" y="68" text-anchor="middle" fill="#FDE047" font-size="11.5" font-weight="700" font-family="Plus Jakarta Sans, sans-serif">"TensorFlow"</text>
                <text x="213" y="88" text-anchor="middle" fill="#FFFFFF" font-size="10.5" font-family="JetBrains Mono, monospace">"Recommender"</text>
                <text x="213" y="108" text-anchor="middle" fill="#F9A8D4" font-size="9.5" font-family="JetBrains Mono, monospace">"Asah 2026"</text>

                <path d="M266 84 L302 84" stroke="#FFFFFF" stroke-width="2.2" stroke-dasharray="4 4" />

                <rect x="302" y="48" width="92" height="72" rx="14" fill="rgba(15, 23, 42, 0.72)" stroke="rgba(255,255,255,0.45)" />
                <text x="348" y="79" text-anchor="middle" fill="#FFFFFF" font-size="11" font-weight="600" font-family="Plus Jakarta Sans, sans-serif">"REST API"</text>
                <text x="348" y="98" text-anchor="middle" fill="#6EE7B7" font-size="9.5" font-family="JetBrains Mono, monospace">"Top-K Menu"</text>
            </svg>
        }.into_any()
    } else if id.contains("ml-") {
        view! {
            <svg class="proj-art-svg" viewBox="0 0 420 170" role="img" aria-label="Ilustrasi Supervised & Unsupervised ML Pipelines">
                <defs>
                    <linearGradient id="auroraMl" x1="0" y1="0" x2="1" y2="1">
                        <stop offset="0%" stop-color="#06B6D4" />
                        <stop offset="52%" stop-color="#8B5CF6" />
                        <stop offset="100%" stop-color="#EC4899" />
                    </linearGradient>
                </defs>
                <rect width="420" height="170" rx="16" fill="url(#auroraMl)" opacity="0.9" />
                <path d="M 24 136 C 120 132, 180 42, 396 34" fill="none" stroke="rgba(255,255,255,0.85)" stroke-width="2.5" stroke-dasharray="6 5" />

                <circle cx="82" cy="108" r="26" fill="rgba(255,255,255,0.16)" />
                <circle cx="74" cy="105" r="6" fill="#6EE7B7" />
                <circle cx="93" cy="114" r="5.5" fill="#6EE7B7" />
                <circle cx="86" cy="94" r="5" fill="#A7F3D0" />

                <circle cx="212" cy="82" r="30" fill="rgba(255,255,255,0.18)" />
                <circle cx="204" cy="78" r="6.5" fill="#FDE047" />
                <circle cx="222" cy="88" r="5.5" fill="#FDE047" />
                <circle cx="214" cy="68" r="5" fill="#FEF08A" />

                <circle cx="336" cy="56" r="26" fill="rgba(255,255,255,0.16)" />
                <circle cx="328" cy="58" r="6" fill="#FDBA74" />
                <circle cx="345" cy="49" r="5.5" fill="#FFFFFF" />
                <circle cx="340" cy="66" r="5" fill="#F9A8D4" />

                <rect x="20" y="16" width="210" height="26" rx="13" fill="rgba(15, 23, 42, 0.58)" />
                <text x="125" y="33" text-anchor="middle" fill="#FFFFFF" font-size="10.5" font-family="JetBrains Mono, monospace">"Scikit-learn · TensorFlow"</text>
            </svg>
        }.into_any()
    } else {
        view! {
            <svg class="proj-art-svg" viewBox="0 0 420 170" role="img" aria-label="Ilustrasi Rust Leptos WebAssembly & Budaya Lampung">
                <defs>
                    <linearGradient id="auroraWasm" x1="0" y1="0" x2="1" y2="1">
                        <stop offset="0%" stop-color="#F59E0B" />
                        <stop offset="48%" stop-color="#F43F5E" />
                        <stop offset="100%" stop-color="#6366F1" />
                    </linearGradient>
                </defs>
                <rect width="420" height="170" rx="16" fill="url(#auroraWasm)" opacity="0.92" />
                <path d="M0 126 Q 105 92, 210 122 T 420 112 L 420 170 L 0 170 Z" fill="rgba(15, 23, 42, 0.28)" />

                <polygon points="95,30 142,57 142,111 95,138 48,111 48,57" fill="rgba(15, 23, 42, 0.76)" stroke="#FDE047" stroke-width="1.8" />
                <text x="95" y="82" text-anchor="middle" fill="#FDE047" font-size="12.5" font-weight="700" font-family="JetBrains Mono, monospace">"WASM"</text>
                <text x="95" y="101" text-anchor="middle" fill="#FFFFFF" font-size="9.5" font-family="JetBrains Mono, monospace">"~213 KB"</text>

                <path d="M148 84 L246 84" stroke="#FFFFFF" stroke-width="2.2" stroke-dasharray="5 4" />
                <text x="197" y="73" text-anchor="middle" fill="#FFFFFF" font-size="10" font-family="JetBrains Mono, monospace">"60fps + RLS"</text>

                <rect x="250" y="42" width="142" height="84" rx="18" fill="rgba(15, 23, 42, 0.76)" stroke="rgba(255,255,255,0.65)" stroke-width="1.5" />
                <text x="321" y="77" text-anchor="middle" fill="#FFFFFF" font-size="12" font-weight="600" font-family="Plus Jakarta Sans, sans-serif">"Supabase + AI"</text>
                <text x="321" y="103" text-anchor="middle" fill="#FDE047" font-size="15">"ꤰ · ꤱ · ꤲ"</text>
            </svg>
        }.into_any()
    }
}
