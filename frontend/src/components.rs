use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use crate::api::{
    has_supabase_config, post_chat, post_pantun, public_asset_url, submit_contact,
    submit_guestbook, ApiError, ChatTurn, PantunResponse,
};
use crate::data::{Project, Skill};
use crate::i18n::{get_copy, Lang, AKSARA_LAMPUNG};

/// Sleek Multilingual Greeting Preloader Curtain (inspired by ilhamjagad & enjuen).
#[component]
pub fn GreetingPreloader(
    done: ReadSignal<bool>,
    set_done: WriteSignal<bool>,
    reduced_motion: ReadSignal<bool>,
) -> impl IntoView {
    let words = ["Tabik Pun.", "Halo.", "Hello.", "ꤰ ꤱ ꤲ"];
    let (step, set_step) = signal(0_usize);

    Effect::new(move |_| {
        if reduced_motion.get() {
            set_done.set(true);
            return;
        }
        spawn_local(async move {
            for i in 1..4 {
                gloo_timers::future::TimeoutFuture::new(320).await;
                if done.get_untracked() {
                    return;
                }
                set_step.set(i);
            }
            gloo_timers::future::TimeoutFuture::new(380).await;
            set_done.set(true);
        });
    });

    view! {
        <div
            class="preloader-curtain"
            class:is-hidden=move || done.get()
            aria-hidden=move || done.get().to_string()
        >
            <div class="preloader-inner">
                <span class="preloader-dot"></span>
                <span class="preloader-word">{move || words[step.get()]}</span>
            </div>
            <button
                type="button"
                class="preloader-skip"
                on:click=move |_| set_done.set(true)
            >
                "Skip →"
            </button>
        </div>
    }
}

/// Interactive 60fps Canvas 2D Way-River & Constellation Particle Field (Rust/WASM).
/// Connects nearby gold/cyan nodes and reacts to pointer movement; disabled when `reduced_motion` is true.
#[component]
pub fn WayParticleCanvas(
    reduced_motion: ReadSignal<bool>,
    pointer_x: ReadSignal<f64>,
    pointer_y: ReadSignal<f64>,
) -> impl IntoView {
    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();

    Effect::new(move |_| {
        if reduced_motion.get() {
            return;
        }
        let Some(canvas_el) = canvas_ref.get() else {
            return;
        };
        let canvas: web_sys::HtmlCanvasElement = canvas_el;
        let Some(win) = web_sys::window() else {
            return;
        };
        let w = win.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1200.0);
        let h = win.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0);
        canvas.set_width(w as u32);
        canvas.set_height(h as u32);

        let Ok(Some(ctx_obj)) = canvas.get_context("2d") else {
            return;
        };
        let Ok(ctx) = ctx_obj.dyn_into::<web_sys::CanvasRenderingContext2d>() else {
            return;
        };

        // 28 lightweight particles (fast 60fps even on mid-tier devices)
        let mut pts: Vec<(f64, f64, f64, f64, bool)> = (0..28)
            .map(|i| {
                let fi = i as f64;
                let x = ((fi * 173.3) % w).abs();
                let y = ((fi * 97.7) % h).abs();
                let vx = ((fi % 5.0) - 2.0) * 0.18;
                let vy = 0.22 + (fi % 4.0) * 0.08;
                (x, y, vx, vy, i % 3 == 0)
            })
            .collect();

        let raf_cb: std::rc::Rc<std::cell::RefCell<Option<wasm_bindgen::closure::Closure<dyn FnMut()>>>> =
            std::rc::Rc::new(std::cell::RefCell::new(None));
        let raf_cb_clone = raf_cb.clone();
        let win_clone = win.clone();

        *raf_cb.borrow_mut() = Some(wasm_bindgen::closure::Closure::new(move || {
            if reduced_motion.get_untracked() {
                return;
            }
            let cw = canvas.width() as f64;
            let ch = canvas.height() as f64;
            ctx.clear_rect(0.0, 0.0, cw, ch);

            let mx = pointer_x.get_untracked();
            let my = pointer_y.get_untracked();

            for p in pts.iter_mut() {
                p.0 += p.2;
                p.1 += p.3;
                if p.0 < 0.0 { p.0 = cw; }
                if p.0 > cw { p.0 = 0.0; }
                if p.1 > ch { p.1 = 0.0; }

                // Gentle cursor attraction/ripple
                let dx = mx - p.0;
                let dy = my - p.1;
                let dist2 = dx * dx + dy * dy;
                if dist2 < 22000.0 && dist2 > 4.0 {
                    p.0 += dx * 0.008;
                    p.1 += dy * 0.008;
                }
            }

            // Draw connecting lines
            ctx.set_line_width(0.8);
            for i in 0..pts.len() {
                for j in (i + 1)..pts.len() {
                    let dx = pts[i].0 - pts[j].0;
                    let dy = pts[i].1 - pts[j].1;
                    let d2 = dx * dx + dy * dy;
                    if d2 < 19000.0 {
                        let alpha = (1.0 - d2 / 19000.0) * 0.28;
                        ctx.set_stroke_style_str(&format!("rgba(34, 211, 238, {alpha:.2})"));
                        ctx.begin_path();
                        ctx.move_to(pts[i].0, pts[i].1);
                        ctx.line_to(pts[j].0, pts[j].1);
                        ctx.stroke();
                    }
                }
            }

            // Draw nodes
            for p in pts.iter() {
                ctx.set_fill_style_str(if p.4 {
                    "rgba(245, 196, 81, 0.78)"
                } else {
                    "rgba(34, 211, 238, 0.65)"
                });
                ctx.begin_path();
                let _ = ctx.arc(p.0, p.1, if p.4 { 2.4 } else { 1.8 }, 0.0, std::f64::consts::TAU);
                ctx.fill();
            }

            if let Some(cb) = raf_cb_clone.borrow().as_ref() {
                let _ = win_clone.request_animation_frame(cb.as_ref().unchecked_ref());
            }
        }));

        if let Some(cb) = raf_cb.borrow().as_ref() {
            let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
        };
    });

    view! {
        <Show when=move || !reduced_motion.get()>
            <canvas node_ref=canvas_ref class="way-canvas" aria-hidden="true"></canvas>
        </Show>
    }
}

/// Atmospheric Krakatau Ridge + Subtle Way Horizon + Floating Aksara Particles (ekawahyu style).
#[component]
pub fn KrakatauParallaxHeroBg(
    scroll_progress: ReadSignal<f64>,
    reduced_motion: ReadSignal<bool>,
) -> impl IntoView {
    let ridge_style = move || {
        if reduced_motion.get() {
            "transform: none;".to_string()
        } else {
            format!("transform: translate3d(0, {:.1}px, 0);", scroll_progress.get() * 54.0)
        }
    };

    let word_style = move || {
        if reduced_motion.get() {
            "transform: none;".to_string()
        } else {
            format!("transform: translate3d(0, {:.1}px, 0);", scroll_progress.get() * 84.0)
        }
    };

    view! {
        <div class="scenic-bg" aria-hidden="true">
            <div class="aurora-mesh"></div>
            <div class="tapis-grid-overlay"></div>
            <div class="starfield">
                <span class="star s1"></span>
                <span class="star s2"></span>
                <span class="star s3"></span>
                <span class="star s4"></span>
                <span class="star s5"></span>
                <span class="star s6"></span>
            </div>

            <div class="scenic-giant-word" style=word_style>"LAMPUNG"</div>

            <svg
                class="krakatau-svg"
                style=ridge_style
                viewBox="0 0 1440 280"
                preserveAspectRatio="none"
            >
                <defs>
                    <linearGradient id="krakatauGrad" x1="0%" y1="0%" x2="0%" y2="100%">
                        <stop offset="0%" stop-color="#141B2D" stop-opacity="0.96" />
                        <stop offset="100%" stop-color="#07090F" stop-opacity="1" />
                    </linearGradient>
                    <linearGradient id="wayLine" x1="0%" y1="0%" x2="100%" y2="0%">
                        <stop offset="0%" stop-color="#22D3EE" stop-opacity="0" />
                        <stop offset="30%" stop-color="#22D3EE" stop-opacity="0.55" />
                        <stop offset="55%" stop-color="#F5C451" stop-opacity="0.75" />
                        <stop offset="80%" stop-color="#E63946" stop-opacity="0.5" />
                        <stop offset="100%" stop-color="#E63946" stop-opacity="0" />
                    </linearGradient>
                </defs>
                <path
                    d="M0 240 L170 175 L310 205 L480 108 L600 172 L740 68 L870 164 L1040 116 L1210 188 L1350 138 L1440 198 L1440 280 L0 280 Z"
                    fill="url(#krakatauGrad)"
                />
                <path
                    d="M0 256 Q360 236 720 256 T1440 256"
                    fill="none"
                    stroke="url(#wayLine)"
                    stroke-width="1.8"
                />
            </svg>
        </div>
    }
}

/// Live Rotating Role Line (inspired by enjuen & zaki-ramadhan).
#[component]
pub fn TypingRoleTicker(reduced_motion: ReadSignal<bool>) -> impl IntoView {
    let roles = [
        "Full-Stack Engineer",
        "Rust & WebAssembly",
        "Serverless Architect",
        "Lampung Tech Crafter",
    ];
    let (idx, set_idx) = signal(0_usize);

    Effect::new(move |_| {
        if reduced_motion.get() {
            return;
        }
        spawn_local(async move {
            loop {
                gloo_timers::future::TimeoutFuture::new(2500).await;
                set_idx.update(|i| *i = (*i + 1) % roles.len());
            }
        });
    });

    view! {
        <div class="role-ticker">
            <span class="status-dot" aria-hidden="true"></span>
            <span class="ticker-role">{move || roles[idx.get()]}</span>
            <span class="ticker-cursor" aria-hidden="true"></span>
        </div>
    }
}

/// Sleek Glassmorphic 3D Swinging Developer Lanyard (inspired by ilhamjagad).
#[component]
pub fn DeveloperLanyard3D(
    lang: ReadSignal<Lang>,
    owner_name: String,
    reduced_motion: ReadSignal<bool>,
) -> impl IntoView {
    let (tilt_x, set_tilt_x) = signal(0.0_f64);
    let (tilt_y, set_tilt_y) = signal(0.0_f64);
    let (sheen_x, set_sheen_x) = signal(50.0_f64);
    let (sheen_y, set_sheen_y) = signal(25.0_f64);
    let (nudged, set_nudged) = signal(false);

    let on_move = move |ev: web_sys::MouseEvent| {
        if reduced_motion.get() {
            return;
        }
        if let Some(target) = ev.current_target() {
            if let Ok(el) = target.dyn_into::<web_sys::HtmlElement>() {
                let rect = el.get_bounding_client_rect();
                if rect.width() > 0.0 && rect.height() > 0.0 {
                    let px = ((ev.client_x() as f64 - rect.left()) / rect.width()).clamp(0.0, 1.0);
                    let py = ((ev.client_y() as f64 - rect.top()) / rect.height()).clamp(0.0, 1.0);
                    let nx = px * 2.0 - 1.0;
                    let ny = py * 2.0 - 1.0;
                    set_tilt_y.set((nx * 18.0).clamp(-18.0, 18.0));
                    set_tilt_x.set((-ny * 14.0).clamp(-14.0, 14.0));
                    set_sheen_x.set(px * 100.0);
                    set_sheen_y.set(py * 100.0);
                }
            }
        }
    };

    let on_leave = move |_| {
        set_tilt_x.set(0.0);
        set_tilt_y.set(0.0);
        set_sheen_x.set(50.0);
        set_sheen_y.set(25.0);
    };

    let card_style = move || {
        if reduced_motion.get() {
            "transform: none;".to_string()
        } else {
            let extra_y = if nudged.get() { 14.0 } else { 0.0 };
            format!(
                "transform: perspective(1000px) rotateX({:.2}deg) rotateY({:.2}deg);",
                tilt_x.get(),
                tilt_y.get() + extra_y
            )
        }
    };

    let sheen_style = move || {
        format!(
            "background: radial-gradient(circle at {:.0}% {:.0}%, rgba(255,255,255,0.18), transparent 55%);",
            sheen_x.get(),
            sheen_y.get()
        )
    };

    view! {
        <div
            class="lanyard-wrap"
            on:mousemove=on_move
            on:mouseleave=on_leave
        >
            <div class="lanyard-strap" aria-hidden="true">
                <span class="strap-tapis"></span>
                <span class="strap-clip"></span>
            </div>

            <button
                type="button"
                class="id-badge-3d"
                style=card_style
                on:click=move |_| set_nudged.update(|v| *v = !*v)
                aria-label="Kartu ID Developer 3D interaktif"
            >
                <div class="badge-sheen" style=sheen_style aria-hidden="true"></div>
                <div class="badge-hole" aria-hidden="true"></div>
                <div class="badge-top-row">
                    <span class="badge-org">"WAY-OS · 2026"</span>
                    <span class="badge-live">"● OPEN TO WORK"</span>
                </div>

                <div class="badge-emblem">
                    <svg
                        class="siger-svg"
                        viewBox="0 0 240 116"
                        role="img"
                        aria-label="Emblem Siger Lampung emas berpadu sirkuit PCB"
                    >
                        <defs>
                            <linearGradient id="lanyardGold" x1="0%" y1="0%" x2="100%" y2="100%">
                                <stop offset="0%" stop-color="#FFF0B3" />
                                <stop offset="50%" stop-color="#F5C451" />
                                <stop offset="100%" stop-color="#B8801A" />
                            </linearGradient>
                        </defs>
                        <g stroke="#22D3EE" stroke-width="1.2" fill="none" opacity="0.65">
                            <path d="M14 34 H48 L62 48" />
                            <circle cx="14" cy="34" r="2.6" fill="#22D3EE" />
                            <path d="M226 34 H192 L178 48" />
                            <circle cx="226" cy="34" r="2.6" fill="#10B981" />
                        </g>
                        <path
                            d="M36 90 L45 54 L63 70 L79 34 L98 63 L120 14 L142 63 L161 34 L177 70 L195 54 L204 90 Q120 108 36 90 Z"
                            fill="url(#lanyardGold)"
                            stroke="rgba(255,248,220,0.85)"
                            stroke-width="1.2"
                        />
                        <polygon points="120,46 131,64 120,82 109,64" fill="#090D16" stroke="#22D3EE" stroke-width="1.3" />
                        <polygon points="120,54 126,64 120,74 114,64" fill="#E63946" />
                    </svg>
                </div>

                <div class="badge-identity">
                    <div class="badge-name">{owner_name}</div>
                    <div class="badge-role">{move || get_copy(lang.get()).lanyard_role}</div>
                </div>

                <div class="badge-metrics">
                    <span>"WASM32"</span>
                    <span>{move || format!("RX {:+.0}°", tilt_x.get())}</span>
                    <span>{move || format!("RY {:+.0}°", tilt_y.get())}</span>
                </div>

                <div class="badge-barcode" aria-hidden="true">
                    <span>"ꤰ ꤱ ꤲ · LAMPUNG"</span>
                </div>
            </button>

            <p class="lanyard-hint">{move || get_copy(lang.get()).lanyard_hint}</p>
        </div>
    }
}

/// Sleek Hairline Infinite Marquee Ribbon.
#[component]
pub fn MarqueeRibbon(reduced_motion: ReadSignal<bool>) -> impl IntoView {
    let items = [
        "RUST + LEPTOS WASM",
        "·",
        "KAIN TAPIS LAMPUNG",
        "·",
        "HAD LAMPUNG ꤰꤱꤲ",
        "·",
        "SUPABASE RLS",
        "·",
        "VERCEL EDGE",
        "·",
        "WAY SEKAMPUNG",
        "·",
    ];

    view! {
        <div class="marquee-strip" class:marquee-static=move || reduced_motion.get() aria-hidden="true">
            <div class="marquee-track">
                {items
                    .into_iter()
                    .chain(items.into_iter())
                    .map(|txt| view! { <span class="marquee-item">{txt}</span> })
                    .collect_view()}
            </div>
        </div>
    }
}

/// Matte Dark Bento Filterable Tech Stack (zaki-ramadhan style).
#[component]
pub fn FilterableStackBento(
    lang: ReadSignal<Lang>,
    skills: ReadSignal<Vec<Skill>>,
    from_supabase: ReadSignal<bool>,
) -> impl IntoView {
    let (filter, set_filter) = signal("All");

    let filtered_skills = move || {
        let f = filter.get();
        skills
            .get()
            .into_iter()
            .filter(|s| {
                if f == "All" {
                    return true;
                }
                let lower = s.name.to_lowercase();
                match f {
                    "Systems" => lower.contains("rust") || lower.contains("leptos") || lower.contains("wasm"),
                    "Backend" => lower.contains("supabase") || lower.contains("sql") || lower.contains("api"),
                    "Mobile" => lower.contains("react") || lower.contains("mobile") || lower.contains("native"),
                    _ => true,
                }
            })
            .collect::<Vec<_>>()
    };

    view! {
        <div class="bento-card reveal-on-scroll">
            <div class="card-head">
                <h3>{move || get_copy(lang.get()).skills_label}</h3>
                <span class="status-pill pill-emerald">
                    {move || {
                        if from_supabase.get() {
                            get_copy(lang.get()).data_source_supabase
                        } else {
                            get_copy(lang.get()).data_source_local
                        }
                    }}
                </span>
            </div>

            <div class="filter-tabs" role="tablist">
                {["All", "Systems", "Backend", "Mobile"]
                    .into_iter()
                    .map(|cat| {
                        view! {
                            <button
                                type="button"
                                class="filter-pill"
                                class:is-active=move || filter.get() == cat
                                on:click=move |_| set_filter.set(cat)
                            >
                                {cat}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            <ul class="stack-grid">
                <For
                    each=filtered_skills
                    key=|s| s.name.clone()
                    children=move |skill| {
                        view! {
                            <li class="stack-chip">
                                <span class="chip-dot" aria-hidden="true"></span>
                                <span>{skill.name}</span>
                            </li>
                        }
                    }
                />
            </ul>
        </div>
    }
}

/// Interactive IT × Lampung Lab: Live Shell + Aksara ↔ UTF-8 Byte Encoder inside one sleek Bento.
#[component]
pub fn InteractiveItCultureLab(
    lang: ReadSignal<Lang>,
    owner_name: String,
    skills: ReadSignal<Vec<Skill>>,
    projects: ReadSignal<Vec<Project>>,
) -> impl IntoView {
    let (selected, set_selected) = signal::<Vec<usize>>(vec![0, 1, 2]);
    let (shell_out, set_shell_out) = signal(
        "✓ wasm32 online · klik perintah: whoami | stack | projects | aksara".to_string(),
    );
    let owner_stored = StoredValue::new(owner_name);

    let run_cmd = move |cmd: &'static str| {
        let text = match cmd {
            "whoami" => format!(
                "$ whoami -> {} · Informatics · Lampung, Indonesia",
                owner_stored.get_value()
            ),
            "stack" => {
                let s = skills
                    .get()
                    .into_iter()
                    .map(|x| x.name)
                    .collect::<Vec<_>>()
                    .join(" · ");
                format!("$ cat stack.toml -> [{s}] + Vercel + Gemini")
            }
            "projects" => {
                let p = projects
                    .get()
                    .into_iter()
                    .map(|x| x.title)
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("$ ls archive/ -> {p}")
            }
            "aksara" => "$ aksara --lampung -> ꤰ(ka) ꤱ(ga) ꤲ(nga) · UTF-8 U+A930..U+A95F".to_string(),
            _ => "ready".to_string(),
        };
        set_shell_out.set(text);
    };

    let combined_glyphs = move || {
        selected
            .get()
            .into_iter()
            .map(|i| AKSARA_LAMPUNG[i].glyph)
            .collect::<Vec<_>>()
            .join(" ")
    };

    let combined_latin = move || {
        selected
            .get()
            .into_iter()
            .map(|i| AKSARA_LAMPUNG[i].latin)
            .collect::<Vec<_>>()
            .join(" · ")
    };

    let combined_hex = move || {
        selected
            .get()
            .into_iter()
            .flat_map(|i| {
                AKSARA_LAMPUNG[i]
                    .glyph
                    .as_bytes()
                    .iter()
                    .map(|b| format!("{b:02X}"))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>()
            .join(" ")
    };

    view! {
        <div class="bento-card lab-card reveal-on-scroll">
            <div class="card-head">
                <div>
                    <h3>{move || get_copy(lang.get()).lab_title}</h3>
                    <p class="card-sub">{move || get_copy(lang.get()).lab_desc}</p>
                </div>
                <div class="lab-actions">
                    <span class="status-pill pill-crimson">"needs_review"</span>
                    <button
                        type="button"
                        class="btn-subtle"
                        on:click=move |_| set_selected.set(Vec::new())
                    >
                        {move || get_copy(lang.get()).lab_clear}
                    </button>
                </div>
            </div>

            <div class="shell-bar">
                <span class="shell-prompt">"waldi@way-os:~$"</span>
                <div class="shell-chips">
                    {["whoami", "stack", "projects", "aksara"]
                        .into_iter()
                        .map(|cmd| {
                            view! {
                                <button type="button" class="shell-btn" on:click=move |_| run_cmd(cmd)>
                                    {cmd}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
                <div class="shell-out">{move || shell_out.get()}</div>
            </div>

            <div class="lab-split">
                <div class="glyph-grid">
                    {AKSARA_LAMPUNG
                        .iter()
                        .enumerate()
                        .map(|(idx, item)| {
                            view! {
                                <button
                                    type="button"
                                    class="glyph-key"
                                    on:click=move |_| {
                                        set_selected.update(|list| {
                                            if list.len() >= 10 {
                                                list.remove(0);
                                            }
                                            list.push(idx);
                                        });
                                    }
                                >
                                    <span class="gk-char">{item.glyph}</span>
                                    <span class="gk-latin">{item.latin}</span>
                                </button>
                            }
                        })
                        .collect_view()}
                </div>

                <div class="lab-screen">
                    <div class="screen-row">
                        <span class="screen-label">"AKSARA OUTPUT"</span>
                        <div class="screen-aksara">
                            {move || {
                                let s = combined_glyphs();
                                if s.is_empty() { "—".to_string() } else { s }
                            }}
                        </div>
                        <div class="screen-latin">
                            {move || {
                                let s = combined_latin();
                                if s.is_empty() { "Klik aksara di kiri".to_string() } else { s }
                            }}
                        </div>
                    </div>

                    <div class="screen-row">
                        <span class="screen-label">"UTF-8 HEX BUFFER"</span>
                        <code class="screen-hex">
                            {move || {
                                let h = combined_hex();
                                if h.is_empty() { "00 00 00".to_string() } else { h }
                            }}
                        </code>
                    </div>
                </div>
            </div>
        </div>
    }
}

/// Interactive Glassmorphic Project Folder Card (ekawahyu / styfensagala inspired).
#[component]
pub fn ProjectFolderCard(
    project: Project,
    lang: ReadSignal<Lang>,
) -> impl IntoView {
    let (opened, set_opened) = signal(true);
    let img_url = project.image_path.as_deref().and_then(public_asset_url);
    let title_alt = format!("Pratinjau proyek {}", project.title);
    let year_label = project
        .year
        .map(|y| y.to_string())
        .unwrap_or_else(|| "2026".to_string());
    let slug = project.id.clone();

    view! {
        <article class="folder-card reveal-on-scroll" class:is-open=move || opened.get()>
            <div class="folder-tab">
                <span class="folder-year">{year_label}</span>
                <span class="folder-slug">{format!("repo://{slug}")}</span>
            </div>

            <div class="folder-body">
                <div class="folder-top">
                    <h3 class="folder-title">{project.title}</h3>
                    {if project.needs_review {
                        view! {
                            <span class="status-pill pill-crimson" title="needs_review">
                                {move || get_copy(lang.get()).project_needs_review}
                            </span>
                        }
                        .into_any()
                    } else {
                        view! { <span class="status-pill pill-emerald">"● SHIPPED"</span> }.into_any()
                    }}
                </div>

                <Show when=move || opened.get()>
                    <div class="folder-content">
                        {img_url.clone().map(|src| {
                            view! {
                                <div class="project-media">
                                    <img src=src alt=title_alt.clone() loading="lazy" decoding="async" />
                                </div>
                            }
                        })}
                        <p class="folder-summary">{project.summary.clone()}</p>
                        <ul class="tag-list" aria-label="Teknologi proyek">
                            {project
                                .tags
                                .clone()
                                .into_iter()
                                .map(|tag| view! { <li class="tag-chip">{tag}</li> })
                                .collect_view()}
                        </ul>
                    </div>
                </Show>

                <button
                    type="button"
                    class="folder-toggle"
                    on:click=move |_| set_opened.update(|v| *v = !*v)
                >
                    {move || {
                        if opened.get() {
                            get_copy(lang.get()).folder_close_hint
                        } else {
                            get_copy(lang.get()).folder_tap_hint
                        }
                    }}
                </button>
            </div>
        </article>
    }
}

fn map_api_error(err: &ApiError, lang: Lang) -> String {
    let c = get_copy(lang);
    if err.status == 429 || err.code == "RATE_LIMITED" {
        return c.err_rate_limit.to_string();
    }
    if err.status == 502 || err.code == "UPSTREAM_ERROR" {
        return c.err_upstream.to_string();
    }
    if err.status == 400 || err.code == "BAD_REQUEST" {
        return c.err_bad_request.to_string();
    }
    if !err.message.is_empty() && err.status >= 400 {
        return format!("{} ({})", c.err_generic, err.code);
    }
    c.err_generic.to_string()
}

/// Unified Dark Studio AI Console (/api/chat + /api/pantun).
#[component]
pub fn AiPavilion(lang: ReadSignal<Lang>) -> impl IntoView {
    let (messages, set_messages) = signal::<Vec<ChatTurn>>(Vec::new());
    let (chat_input, set_chat_input) = signal(String::new());
    let (chat_loading, set_chat_loading) = signal(false);
    let (chat_error, set_chat_error) = signal::<Option<String>>(None);

    let send_chat_message = move |raw_text: String| {
        let trimmed = raw_text.trim().to_string();
        if trimmed.is_empty() || chat_loading.get() {
            return;
        }
        let clipped: String = trimmed.chars().take(500).collect();
        let current_lang = lang.get();
        let prev_history = messages.get();

        set_chat_error.set(None);
        set_chat_input.set(String::new());
        set_messages.update(|list| {
            list.push(ChatTurn {
                role: "user".to_string(),
                content: clipped.clone(),
            });
        });
        set_chat_loading.set(true);

        spawn_local(async move {
            match post_chat(&clipped, current_lang.code(), &prev_history).await {
                Ok(resp) => {
                    set_messages.update(|list| {
                        list.push(ChatTurn {
                            role: "assistant".to_string(),
                            content: resp.reply,
                        });
                    });
                }
                Err(err) => {
                    set_chat_error.set(Some(map_api_error(&err, current_lang)));
                }
            }
            set_chat_loading.set(false);
        });
    };

    let on_chat_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        send_chat_message(chat_input.get());
    };

    let (topic, set_topic) = signal(String::new());
    let (pantun_loading, set_pantun_loading) = signal(false);
    let (pantun_result, set_pantun_result) = signal::<Option<PantunResponse>>(None);
    let (pantun_error, set_pantun_error) = signal::<Option<String>>(None);

    let trigger_pantun = move |raw_topic: String| {
        let trimmed = raw_topic.trim().to_string();
        if trimmed.is_empty() || pantun_loading.get() {
            return;
        }
        let clipped: String = trimmed.chars().take(60).collect();
        let current_lang = lang.get();

        set_pantun_error.set(None);
        set_pantun_loading.set(true);

        spawn_local(async move {
            match post_pantun(&clipped, current_lang.code()).await {
                Ok(resp) => set_pantun_result.set(Some(resp)),
                Err(err) => set_pantun_error.set(Some(map_api_error(&err, current_lang))),
            }
            set_pantun_loading.set(false);
        });
    };

    let on_pantun_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        trigger_pantun(topic.get());
    };

    view! {
        <div class="ai-grid">
            <div class="bento-card reveal-on-scroll">
                <div class="card-head">
                    <h3>{move || get_copy(lang.get()).chat_title}</h3>
                    <span class="status-pill pill-cyan">{move || lang.get().code().to_uppercase()}</span>
                </div>
                <p class="card-sub">{move || get_copy(lang.get()).chat_notice}</p>

                <div class="chat-log" role="log" aria-live="polite">
                    <Show
                        when=move || !messages.get().is_empty()
                        fallback=move || {
                            view! {
                                <div class="chat-empty">
                                    <p>{move || get_copy(lang.get()).chat_empty}</p>
                                    <div class="chip-row">
                                        <button
                                            type="button"
                                            class="suggestion-chip"
                                            on:click=move |_| {
                                                send_chat_message(
                                                    get_copy(lang.get()).chat_suggestion_1.to_string(),
                                                );
                                            }
                                        >
                                            {move || get_copy(lang.get()).chat_suggestion_1}
                                        </button>
                                        <button
                                            type="button"
                                            class="suggestion-chip"
                                            on:click=move |_| {
                                                send_chat_message(
                                                    get_copy(lang.get()).chat_suggestion_2.to_string(),
                                                );
                                            }
                                        >
                                            {move || get_copy(lang.get()).chat_suggestion_2}
                                        </button>
                                    </div>
                                </div>
                            }
                        }
                    >
                        <For
                            each=move || messages.get().into_iter().enumerate()
                            key=|(idx, _)| *idx
                            children=move |(_, turn)| {
                                let is_user = turn.role == "user";
                                view! {
                                    <div class=if is_user { "chat-bubble bubble-user" } else { "chat-bubble bubble-bot" }>
                                        <span class="bubble-role">{if is_user { "USER" } else { "ASSISTANT" }}</span>
                                        <p>{turn.content}</p>
                                    </div>
                                }
                            }
                        />
                    </Show>
                    <Show when=move || chat_loading.get()>
                        <p class="status-note">{move || get_copy(lang.get()).chat_thinking}</p>
                    </Show>
                </div>

                {move || {
                    chat_error.get().map(|err| {
                        view! { <p class="error-banner" role="alert">{err}</p> }
                    })
                }}

                <form class="chat-form" on:submit=on_chat_submit>
                    <label class="sr-only" for="chat-input">
                        {move || get_copy(lang.get()).chat_placeholder}
                    </label>
                    <input
                        id="chat-input"
                        type="text"
                        maxlength="500"
                        placeholder=move || get_copy(lang.get()).chat_placeholder
                        prop:value=move || chat_input.get()
                        on:input=move |ev| set_chat_input.set(event_target_value(&ev))
                        disabled=move || chat_loading.get()
                    />
                    <button
                        type="submit"
                        class="btn-primary-cyan"
                        disabled=move || chat_loading.get() || chat_input.get().trim().is_empty()
                    >
                        {move || get_copy(lang.get()).chat_send}
                    </button>
                </form>
            </div>

            <div class="bento-card card-tapis-accent reveal-on-scroll">
                <div class="card-head">
                    <h3>{move || get_copy(lang.get()).pantun_title}</h3>
                    <span class="status-pill pill-crimson">"needs_review"</span>
                </div>
                <p class="card-sub">{move || get_copy(lang.get()).pantun_subtitle}</p>

                <div class="chip-row">
                    {["Kopi Lampung", "Rust WASM", "Krakatau"]
                        .into_iter()
                        .map(|preset| {
                            view! {
                                <button
                                    type="button"
                                    class="suggestion-chip chip-gold"
                                    on:click=move |_| {
                                        set_topic.set(preset.to_string());
                                        trigger_pantun(preset.to_string());
                                    }
                                >
                                    {preset}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>

                <form class="pantun-form" on:submit=on_pantun_submit>
                    <label class="sr-only" for="pantun-topic">
                        {move || get_copy(lang.get()).pantun_placeholder}
                    </label>
                    <input
                        id="pantun-topic"
                        type="text"
                        maxlength="60"
                        placeholder=move || get_copy(lang.get()).pantun_placeholder
                        prop:value=move || topic.get()
                        on:input=move |ev| set_topic.set(event_target_value(&ev))
                        disabled=move || pantun_loading.get()
                    />
                    <button
                        type="submit"
                        class="btn-primary-gold"
                        disabled=move || pantun_loading.get() || topic.get().trim().is_empty()
                    >
                        {move || {
                            if pantun_loading.get() {
                                get_copy(lang.get()).pantun_loading
                            } else {
                                get_copy(lang.get()).pantun_generate
                            }
                        }}
                    </button>
                </form>

                {move || {
                    pantun_error.get().map(|err| {
                        view! { <p class="error-banner" role="alert">{err}</p> }
                    })
                }}

                {move || {
                    pantun_result.get().map(|res| {
                        view! {
                            <blockquote class="pantun-card">
                                {res
                                    .pantun
                                    .into_iter()
                                    .map(|line| view! { <p class="pantun-line">{line}</p> })
                                    .collect_view()}
                                {res.needs_review.then(|| {
                                    view! {
                                        <footer class="pantun-review">
                                            {move || get_copy(lang.get()).pantun_review_note}
                                        </footer>
                                    }
                                })}
                            </blockquote>
                        }
                    })
                }}
            </div>
        </div>
    }
}

/// Guestbook & Direct Contact inside unified dark studio bento.
#[component]
pub fn ContactShore(lang: ReadSignal<Lang>) -> impl IntoView {
    let configured = has_supabase_config();

    let (gb_name, set_gb_name) = signal(String::new());
    let (gb_msg, set_gb_msg) = signal(String::new());
    let (gb_status, set_gb_status) = signal::<Option<Result<String, String>>>(None);
    let (gb_busy, set_gb_busy) = signal(false);

    let (ct_name, set_ct_name) = signal(String::new());
    let (ct_email, set_ct_email) = signal(String::new());
    let (ct_msg, set_ct_msg) = signal(String::new());
    let (ct_status, set_ct_status) = signal::<Option<Result<String, String>>>(None);
    let (ct_busy, set_ct_busy) = signal(false);

    let on_guestbook = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        if gb_busy.get() {
            return;
        }
        let n = gb_name.get().trim().to_string();
        let m = gb_msg.get().trim().to_string();
        if n.is_empty() || m.is_empty() {
            return;
        }
        let current_lang = lang.get();
        set_gb_busy.set(true);
        set_gb_status.set(None);
        spawn_local(async move {
            match submit_guestbook(&n, &m).await {
                Ok(()) => {
                    set_gb_name.set(String::new());
                    set_gb_msg.set(String::new());
                    set_gb_status.set(Some(Ok(get_copy(current_lang).guestbook_success.to_string())));
                }
                Err(e) => set_gb_status.set(Some(Err(e))),
            }
            set_gb_busy.set(false);
        });
    };

    let on_contact = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        if ct_busy.get() {
            return;
        }
        let n = ct_name.get().trim().to_string();
        let e = ct_email.get().trim().to_string();
        let m = ct_msg.get().trim().to_string();
        if n.is_empty() || e.is_empty() || m.is_empty() {
            return;
        }
        let current_lang = lang.get();
        set_ct_busy.set(true);
        set_ct_status.set(None);
        spawn_local(async move {
            match submit_contact(&n, &e, &m).await {
                Ok(()) => {
                    set_ct_name.set(String::new());
                    set_ct_email.set(String::new());
                    set_ct_msg.set(String::new());
                    set_ct_status.set(Some(Ok(get_copy(current_lang).contact_success.to_string())));
                }
                Err(err) => set_ct_status.set(Some(Err(err))),
            }
            set_ct_busy.set(false);
        });
    };

    view! {
        <div>
            {(!configured).then(|| {
                view! {
                    <p class="config-notice">
                        {move || get_copy(lang.get()).supabase_unconfigured}
                    </p>
                }
            })}
            <div class="contact-grid">
                <form class="bento-card form-stack reveal-on-scroll" on:submit=on_guestbook>
                    <h3>{move || get_copy(lang.get()).guestbook_title}</h3>
                    <label for="gb-name">{move || get_copy(lang.get()).guestbook_name}</label>
                    <input
                        id="gb-name"
                        type="text"
                        maxlength="100"
                        required
                        prop:value=move || gb_name.get()
                        on:input=move |ev| set_gb_name.set(event_target_value(&ev))
                        disabled=!configured
                    />
                    <label for="gb-msg">{move || get_copy(lang.get()).guestbook_message}</label>
                    <textarea
                        id="gb-msg"
                        rows="3"
                        maxlength="1000"
                        required
                        prop:value=move || gb_msg.get()
                        on:input=move |ev| set_gb_msg.set(event_target_value(&ev))
                        disabled=!configured
                    ></textarea>
                    <button type="submit" class="btn-primary-gold" disabled=move || !configured || gb_busy.get()>
                        {move || get_copy(lang.get()).guestbook_submit}
                    </button>
                    {move || match gb_status.get() {
                        Some(Ok(msg)) => Some(view! { <p class="success-banner">{msg}</p> }.into_any()),
                        Some(Err(err)) => Some(view! { <p class="error-banner" role="alert">{err}</p> }.into_any()),
                        None => None,
                    }}
                </form>

                <form class="bento-card form-stack reveal-on-scroll" on:submit=on_contact>
                    <h3>{move || get_copy(lang.get()).contact_title}</h3>
                    <label for="ct-name">{move || get_copy(lang.get()).guestbook_name}</label>
                    <input
                        id="ct-name"
                        type="text"
                        maxlength="100"
                        required
                        prop:value=move || ct_name.get()
                        on:input=move |ev| set_ct_name.set(event_target_value(&ev))
                        disabled=!configured
                    />
                    <label for="ct-email">{move || get_copy(lang.get()).contact_email}</label>
                    <input
                        id="ct-email"
                        type="email"
                        maxlength="254"
                        required
                        prop:value=move || ct_email.get()
                        on:input=move |ev| set_ct_email.set(event_target_value(&ev))
                        disabled=!configured
                    />
                    <label for="ct-msg">{move || get_copy(lang.get()).contact_message}</label>
                    <textarea
                        id="ct-msg"
                        rows="3"
                        maxlength="5000"
                        required
                        prop:value=move || ct_msg.get()
                        on:input=move |ev| set_ct_msg.set(event_target_value(&ev))
                        disabled=!configured
                    ></textarea>
                    <button type="submit" class="btn-primary-cyan" disabled=move || !configured || ct_busy.get()>
                        {move || get_copy(lang.get()).contact_submit}
                    </button>
                    {move || match ct_status.get() {
                        Some(Ok(msg)) => Some(view! { <p class="success-banner">{msg}</p> }.into_any()),
                        Some(Err(err)) => Some(view! { <p class="error-banner" role="alert">{err}</p> }.into_any()),
                        None => None,
                    }}
                </form>
            </div>
        </div>
    }
}
