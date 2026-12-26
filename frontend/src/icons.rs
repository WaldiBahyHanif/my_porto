use leptos::prelude::*;

/// Crisp inline SVG icons for social actions, tech stack, workflow, and project schematics.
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
            <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="m12 3-1.9 5.8a2 2 0 0 1-1.3 1.3L3 12l5.8 1.9a2 2 0 0 1 1.3 1.3L12 21l1.9-5.8a2 2 0 0 1 1.3-1.3L21 12l-5.8-1.9a2 2 0 0 1-1.3-1.3Z" />
            </svg>
        }.into_any(),
        "brain" => view! {
            <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M9.5 2A2.5 2.5 0 0 1 12 4.5v15a2.5 2.5 0 0 1-4.96.44 2.5 2.5 0 0 1-2.96-3.08 3 3 0 0 1-.34-5.58 2.5 2.5 0 0 1 1.32-4.24 2.5 2.5 0 0 1 4.44-5.04Z" />
                <path d="M14.5 2A2.5 2.5 0 0 0 12 4.5v15a2.5 2.5 0 0 0 4.96.44 2.5 2.5 0 0 0 2.96-3.08 3 3 0 0 0 .34-5.58 2.5 2.5 0 0 0-1.32-4.24 2.5 2.5 0 0 0-4.44-5.04Z" />
            </svg>
        }.into_any(),
        "eye" => view! {
            <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0" />
                <circle cx="12" cy="12" r="3" />
            </svg>
        }.into_any(),
        "server" => view! {
            <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect width="20" height="8" x="2" y="2" rx="2" ry="2" />
                <rect width="20" height="8" x="2" y="14" rx="2" ry="2" />
                <line x1="6" x2="6.01" y1="6" y2="6" />
                <line x1="6" x2="6.01" y1="18" y2="18" />
            </svg>
        }.into_any(),
        "cpu" => view! {
            <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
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

pub fn skill_icon(name: &str) -> impl IntoView {
    let lower = name.to_lowercase();
    if lower.contains("python") {
        view! {
            <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="#F5B731" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M12 2c-4 0-4 2-4 4v2h4v1H6c-2.5 0-4 1.8-4 4.5S3.5 18 6 18h2v-2.5c0-2 1.5-3.5 3.5-3.5h5c1.5 0 2.5-1 2.5-2.5V6c0-2-1.5-4-7-4Z" />
                <path d="M12 22c4 0 4-2 4-4v-2h-4v-1h6c2.5 0 4-1.8 4-4.5S20.5 6 18 6h-2v2.5c0 2-1.5 3.5-3.5 3.5h-5C6 12 5 13 5 14.5V18c0 2 1.5 4 7 4Z" />
            </svg>
        }.into_any()
    } else if lower.contains("tensor") || lower.contains("deep") || lower.contains("scikit") {
        view! {
            <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="#10B981" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <circle cx="6" cy="6" r="2.5" />
                <circle cx="18" cy="6" r="2.5" />
                <circle cx="12" cy="12" r="2.5" />
                <circle cx="6" cy="18" r="2.5" />
                <circle cx="18" cy="18" r="2.5" />
                <path d="m8 7.5 2.2 2.8M16 7.5l-2.2 2.8M8 16.5l2.2-2.8M16 16.5l-2.2-2.8" />
            </svg>
        }.into_any()
    } else if lower.contains("vision") {
        view! {
            <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="#F43F5E" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M3 7V5a2 2 0 0 1 2-2h2M17 3h2a2 2 0 0 1 2 2v2M21 17v2a2 2 0 0 1-2 2h-2M7 21H5a2 2 0 0 1-2-2v-2" />
                <circle cx="12" cy="12" r="3.5" />
            </svg>
        }.into_any()
    } else if lower.contains("sql") || lower.contains("supabase") {
        view! {
            <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="#10B981" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <ellipse cx="12" cy="5" rx="8" ry="3" />
                <path d="M4 5v14c0 1.66 3.58 3 8 3s8-1.34 8-3V5" />
                <path d="M4 12c0 1.66 3.58 3 8 3s8-1.34 8-3" />
            </svg>
        }.into_any()
    } else if lower.contains("rust") || lower.contains("leptos") || lower.contains("webassembly") {
        view! {
            <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="#F5B731" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <polygon points="12 2 21 7 21 17 12 22 3 17 3 7 12 2" />
                <polygon points="12 7 17 9.8 17 14.2 12 17 7 14.2 7 9.8 12 7" />
            </svg>
        }.into_any()
    } else if lower.contains("aws") || lower.contains("cloud") {
        view! {
            <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="#38BDF8" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M17.5 19H9a7 7 0 1 1 6.71-9h1.79a4.5 4.5 0 1 1 0 9Z" />
            </svg>
        }.into_any()
    } else if lower.contains("network") {
        view! {
            <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="#A78BFA" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect x="9" y="2" width="6" height="5" rx="1" />
                <rect x="2" y="17" width="6" height="5" rx="1" />
                <rect x="16" y="17" width="6" height="5" rx="1" />
                <path d="M12 7v5M5 17v-3a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v3" />
            </svg>
        }.into_any()
    } else {
        view! {
            <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="#F43F5E" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <polyline points="16 18 22 12 16 6" />
                <polyline points="8 6 2 12 8 18" />
                <line x1="14" y1="4" x2="10" y2="20" />
            </svg>
        }.into_any()
    }
}

/// Custom architectural SVG cover illustration for each project card so cards look rich and engineered.
pub fn project_schematic(id: &str) -> impl IntoView {
    if id.contains("umkm") {
        view! {
            <svg class="proj-schematic-svg" viewBox="0 0 420 155" role="img" aria-label="Diagram arsitektur AI Menu Recommender UMKM">
                <defs>
                    <linearGradient id="umkmGrad" x1="0" y1="0" x2="1" y2="1">
                        <stop offset="0%" stop-color="#10B981" stop-opacity="0.22" />
                        <stop offset="100%" stop-color="#F5B731" stop-opacity="0.12" />
                    </linearGradient>
                </defs>
                <rect width="420" height="155" rx="12" fill="url(#umkmGrad)" />
                <g stroke="rgba(255,255,255,0.12)" stroke-width="1">
                    <line x1="0" y1="38" x2="420" y2="38" />
                    <line x1="0" y1="78" x2="420" y2="78" />
                    <line x1="0" y1="118" x2="420" y2="118" />
                </g>
                <rect x="24" y="48" width="94" height="58" rx="10" fill="#0E1422" stroke="#10B981" stroke-width="1.6" />
                <text x="71" y="74" text-anchor="middle" fill="#F8FAFC" font-size="11" font-family="JetBrains Mono, monospace">"UMKM Query"</text>
                <text x="71" y="92" text-anchor="middle" fill="#10B981" font-size="9.5" font-family="JetBrains Mono, monospace">"JSON / Chat"</text>

                <path d="M118 77 L160 77" stroke="#F5B731" stroke-width="2" stroke-dasharray="4 4" />

                <rect x="160" y="36" width="106" height="82" rx="12" fill="#0E1422" stroke="#F5B731" stroke-width="1.8" />
                <text x="213" y="65" text-anchor="middle" fill="#F5B731" font-size="11" font-family="JetBrains Mono, monospace">"TensorFlow"</text>
                <text x="213" y="83" text-anchor="middle" fill="#F8FAFC" font-size="10" font-family="JetBrains Mono, monospace">"Ranker + LLM"</text>
                <text x="213" y="101" text-anchor="middle" fill="#94A3B8" font-size="9" font-family="JetBrains Mono, monospace">"Asah 2026"</text>

                <path d="M266 77 L306 77" stroke="#10B981" stroke-width="2" stroke-dasharray="4 4" />

                <rect x="306" y="48" width="90" height="58" rx="10" fill="#0E1422" stroke="#F43F5E" stroke-width="1.6" />
                <text x="351" y="74" text-anchor="middle" fill="#F8FAFC" font-size="11" font-family="JetBrains Mono, monospace">"REST API"</text>
                <text x="351" y="92" text-anchor="middle" fill="#F43F5E" font-size="9.5" font-family="JetBrains Mono, monospace">"Top-K Menu"</text>
            </svg>
        }.into_any()
    } else if id.contains("ml-") {
        view! {
            <svg class="proj-schematic-svg" viewBox="0 0 420 155" role="img" aria-label="Diagram pipeline klasifikasi dan klasterisasi ML">
                <rect width="420" height="155" rx="12" fill="rgba(244,63,94,0.09)" />
                <path d="M35 128 Q145 112 210 75 T385 26" fill="none" stroke="#F5B731" stroke-width="2" stroke-dasharray="5 5" />
                <circle cx="72" cy="106" r="6" fill="#10B981" />
                <circle cx="96" cy="116" r="5" fill="#10B981" />
                <circle cx="84" cy="90" r="5.5" fill="#10B981" />
                <circle cx="112" cy="98" r="4.5" fill="#10B981" />

                <circle cx="212" cy="76" r="24" fill="none" stroke="rgba(245,183,49,0.35)" stroke-dasharray="3 3" />
                <circle cx="206" cy="72" r="5.5" fill="#F5B731" />
                <circle cx="222" cy="82" r="5" fill="#F5B731" />
                <circle cx="214" cy="63" r="4.5" fill="#F5B731" />

                <circle cx="326" cy="46" r="6" fill="#F43F5E" />
                <circle cx="346" cy="38" r="5" fill="#F43F5E" />
                <circle cx="338" cy="58" r="5.5" fill="#F43F5E" />
                <text x="24" y="28" fill="#F8FAFC" font-size="11" font-family="JetBrains Mono, monospace">"Scikit-learn · Supervised + K-Means"</text>
            </svg>
        }.into_any()
    } else {
        view! {
            <svg class="proj-schematic-svg" viewBox="0 0 420 155" role="img" aria-label="Diagram arsitektur Rust Leptos WebAssembly dan Supabase">
                <rect width="420" height="155" rx="12" fill="rgba(245,183,49,0.1)" />
                <polygon points="88,28 134,54 134,106 88,132 42,106 42,54" fill="#0E1422" stroke="#F5B731" stroke-width="1.8" />
                <text x="88" y="77" text-anchor="middle" fill="#F5B731" font-size="12" font-family="JetBrains Mono, monospace">"WASM"</text>
                <text x="88" y="95" text-anchor="middle" fill="#94A3B8" font-size="9.5" font-family="JetBrains Mono, monospace">"165 KB"</text>

                <path d="M140 80 L256 80" stroke="#10B981" stroke-width="2" stroke-dasharray="5 4" />
                <text x="198" y="69" text-anchor="middle" fill="#10B981" font-size="10" font-family="JetBrains Mono, monospace">"RLS + /api"</text>

                <rect x="260" y="42" width="132" height="76" rx="12" fill="#0E1422" stroke="#10B981" stroke-width="1.8" />
                <text x="326" y="74" text-anchor="middle" fill="#F8FAFC" font-size="12" font-family="JetBrains Mono, monospace">"Supabase + AI"</text>
                <text x="326" y="96" text-anchor="middle" fill="#F5B731" font-size="13">"ꤰ ꤱ ꤲ"</text>
            </svg>
        }.into_any()
    }
}
