use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use crate::api::{
    has_supabase_config, post_chat, post_pantun, public_asset_url, submit_contact,
    submit_guestbook, ApiError, ChatTurn, PantunResponse,
};
use crate::data::{Project, Skill};
use crate::i18n::{get_copy, CertRecord, Lang, AKSARA_LAMPUNG, CERTIFICATIONS};
use crate::icons::{project_schematic, skill_icon, social_icon};

/// Smooth Silk Aurora Opening Curtain (glides open via GPU clip-path, zero stiff boxes).
#[component]
pub fn SilkAuroraPreloader(
    done: ReadSignal<bool>,
    set_done: WriteSignal<bool>,
    reduced_motion: ReadSignal<bool>,
) -> impl IntoView {
    let greetings = ["Tabik Pun ✦", "Halo, Saya Waldi", "Applied AI × WebAssembly", "ꤰ · ꤱ · ꤲ"];
    let (step, set_step) = signal(0_usize);

    Effect::new(move |_| {
        if reduced_motion.get() {
            set_done.set(true);
            return;
        }
        spawn_local(async move {
            for i in 1..4 {
                gloo_timers::future::TimeoutFuture::new(310).await;
                if done.get_untracked() {
                    return;
                }
                set_step.set(i);
            }
            gloo_timers::future::TimeoutFuture::new(340).await;
            set_done.set(true);
        });
    });

    view! {
        <div
            class="aurora-curtain"
            class:is-open={move || done.get()}
            aria-hidden={move || done.get().to_string()}
            on:click=move |_| set_done.set(true)
        >
            <div class="curtain-orb orb-a" aria-hidden="true"></div>
            <div class="curtain-orb orb-b" aria-hidden="true"></div>
            <div class="curtain-center">
                <span class="curtain-word">{move || greetings[step.get()]}</span>
            </div>
        </div>
    }
}

/// Full-Viewport 60fps Interactive Flowing "Way" Aurora Silk Ribbons & Bokeh Stream.
#[component]
pub fn FluidAuroraStreamCanvas(
    dark_mode: ReadSignal<bool>,
    reduced_motion: ReadSignal<bool>,
    pointer_x: ReadSignal<f64>,
    pointer_y: ReadSignal<f64>,
    scroll_progress: ReadSignal<f64>,
) -> impl IntoView {
    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();

    Effect::new(move |_| {
        if reduced_motion.get() {
            return;
        }
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        let Some(win) = web_sys::window() else {
            return;
        };

        let resize_to_win = |c: &web_sys::HtmlCanvasElement, w: &web_sys::Window| {
            let width = w.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0) as u32;
            let height = w.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0) as u32;
            c.set_width(width.clamp(320, 1920));
            c.set_height(height.clamp(480, 1200));
        };
        resize_to_win(&canvas, &win);

        let Ok(Some(ctx_obj)) = canvas.get_context("2d") else {
            return;
        };
        let Ok(ctx) = ctx_obj.dyn_into::<web_sys::CanvasRenderingContext2d>() else {
            return;
        };

        #[derive(Clone, Copy)]
        struct Bokeh {
            nx: f64,
            ny: f64,
            speed: f64,
            radius: f64,
            hue_idx: u8,
            phase: f64,
        }

        let mut dots: Vec<Bokeh> = (0..26)
            .map(|i| {
                let fi = i as f64;
                Bokeh {
                    nx: (fi * 0.137) % 1.0,
                    ny: (fi * 0.293) % 1.0,
                    speed: 0.00045 + (fi % 5.0) * 0.00016,
                    radius: 3.0 + (fi % 4.0) * 2.2,
                    hue_idx: (i % 4) as u8,
                    phase: fi * 0.9,
                }
            })
            .collect();

        let mut t = 0.0_f64;
        let raf_cb: std::rc::Rc<std::cell::RefCell<Option<Closure<dyn FnMut()>>>> =
            std::rc::Rc::new(std::cell::RefCell::new(None));
        let raf_clone = raf_cb.clone();
        let win_clone = win.clone();

        *raf_cb.borrow_mut() = Some(Closure::new(move || {
            if !canvas.is_connected() || reduced_motion.get_untracked() {
                return;
            }
            t += 0.018;
            let cw = canvas.width() as f64;
            let ch = canvas.height() as f64;
            ctx.clear_rect(0.0, 0.0, cw, ch);

            let is_dark = dark_mode.get_untracked();
            let sp = scroll_progress.get_untracked();
            let px_norm = (pointer_x.get_untracked() / cw.max(1.0)) - 0.5;
            let py_norm = (pointer_y.get_untracked() / ch.max(1.0)) - 0.5;

            // 3 flowing colorful "Way" river silk wave ribbons
            let ribbons: [(&str, f64, f64, f64); 3] = if is_dark {
                [
                    ("rgba(56, 189, 248, 0.22)", 0.34, 48.0, 1.0),
                    ("rgba(168, 85, 247, 0.20)", 0.54, 62.0, 1.35),
                    ("rgba(244, 63, 94, 0.18)", 0.74, 44.0, 0.85),
                ]
            } else {
                [
                    ("rgba(14, 165, 233, 0.18)", 0.32, 46.0, 1.0),
                    ("rgba(139, 92, 246, 0.16)", 0.54, 60.0, 1.35),
                    ("rgba(245, 158, 11, 0.17)", 0.74, 44.0, 0.85),
                ]
            };

            for (color, base_y, amp, freq) in ribbons {
                ctx.begin_path();
                ctx.set_stroke_style_str(color);
                ctx.set_line_width(2.4);
                let steps = 28;
                for s in 0..=steps {
                    let ratio = (s as f64) / (steps as f64);
                    let x = ratio * cw;
                    let wave = (ratio * 5.2 * freq + t * freq + sp * 4.0).sin() * amp
                        + (ratio * 2.5 - t * 0.7).cos() * (amp * 0.45)
                        + py_norm * 36.0;
                    let y = ch * base_y + wave;
                    if s == 0 {
                        ctx.move_to(x, y);
                    } else {
                        ctx.line_to(x, y);
                    }
                }
                ctx.stroke();
            }

            // Floating colorful bokeh fireflies
            for d in dots.iter_mut() {
                d.ny -= d.speed;
                if d.ny < -0.05 {
                    d.ny = 1.05;
                }
                let sway = (t * 1.1 + d.phase).sin() * 18.0 + px_norm * 26.0;
                let x = d.nx * cw + sway;
                let y = d.ny * ch;

                let fill = match (is_dark, d.hue_idx) {
                    (true, 0) => "rgba(56, 189, 248, 0.55)",
                    (true, 1) => "rgba(192, 132, 252, 0.55)",
                    (true, 2) => "rgba(251, 191, 36, 0.55)",
                    (true, _) => "rgba(251, 113, 133, 0.52)",
                    (false, 0) => "rgba(2, 132, 199, 0.36)",
                    (false, 1) => "rgba(124, 58, 237, 0.34)",
                    (false, 2) => "rgba(245, 158, 11, 0.40)",
                    (false, _) => "rgba(236, 72, 153, 0.34)",
                };
                ctx.set_fill_style_str(fill);
                ctx.begin_path();
                let _ = ctx.arc(x, y, d.radius, 0.0, std::f64::consts::TAU);
                ctx.fill();
            }

            if let Some(cb) = raf_clone.borrow().as_ref() {
                let _ = win_clone.request_animation_frame(cb.as_ref().unchecked_ref());
            }
        }));

        if let Some(cb) = raf_cb.borrow().as_ref() {
            let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
        };
    });

    view! {
        <Show when=move || !reduced_motion.get()>
            <canvas node_ref=canvas_ref class="fluid-aurora-canvas" aria-hidden="true"></canvas>
        </Show>
    }
}

/// Reusable Interactive 3D Perspective Tilt + Cursor-Following Prismatic Spotlight Glass Card.
#[component]
pub fn SpotlightTiltCard(
    #[prop(optional)] extra_class: &'static str,
    #[prop(optional)] stagger_ms: usize,
    reduced_motion: ReadSignal<bool>,
    children: Children,
) -> impl IntoView {
    let (rx, set_rx) = signal(0.0_f64);
    let (ry, set_ry) = signal(0.0_f64);
    let (mx, set_mx) = signal(160.0_f64);
    let (my, set_my) = signal(120.0_f64);
    let (hovering, set_hovering) = signal(false);

    let on_move = move |ev: web_sys::MouseEvent| {
        if reduced_motion.get() {
            return;
        }
        if let Some(target) = ev.current_target() {
            if let Ok(el) = target.dyn_into::<web_sys::HtmlElement>() {
                let rect = el.get_bounding_client_rect();
                if rect.width() > 0.0 && rect.height() > 0.0 {
                    let lx = ev.client_x() as f64 - rect.left();
                    let ly = ev.client_y() as f64 - rect.top();
                    let nx = (lx / rect.width()) * 2.0 - 1.0;
                    let ny = (ly / rect.height()) * 2.0 - 1.0;
                    set_mx.set(lx);
                    set_my.set(ly);
                    set_ry.set((nx * 6.5).clamp(-6.5, 6.5));
                    set_rx.set((-ny * 6.5).clamp(-6.5, 6.5));
                    set_hovering.set(true);
                }
            }
        }
    };

    let on_leave = move |_| {
        set_rx.set(0.0);
        set_ry.set(0.0);
        set_hovering.set(false);
    };

    let card_style = move || {
        if reduced_motion.get() || !hovering.get() {
            format!("--stagger: {stagger_ms}ms;")
        } else {
            format!(
                "--stagger: {stagger_ms}ms; transform: perspective(950px) rotateX({:.2}deg) rotateY({:.2}deg) translate3d(0, -4px, 0);",
                rx.get(),
                ry.get()
            )
        }
    };

    let glow_style = move || {
        if !hovering.get() || reduced_motion.get() {
            "opacity: 0;".to_string()
        } else {
            format!(
                "opacity: 1; background: radial-gradient(300px circle at {:.0}px {:.0}px, rgba(139, 92, 246, 0.22), rgba(14, 165, 233, 0.12) 45%, transparent 72%);",
                mx.get(),
                my.get()
            )
        }
    };

    view! {
        <div
            class=format!("glass-card reveal-on-scroll {extra_class}")
            style=card_style
            on:mousemove=on_move
            on:mouseleave=on_leave
        >
            <div class="card-spotlight-layer" style=glow_style aria-hidden="true"></div>
            <div class="card-inner-content">
                {children()}
            </div>
        </div>
    }
}

/// Character-by-character Typewriter Role Indicator.
#[component]
pub fn LiveTypewriterRole(reduced_motion: ReadSignal<bool>) -> impl IntoView {
    let roles = [
        "Generative AI Engineer · Asah 2026 (Dicoding × GoTo)",
        "Back-End & REST API Architect",
        "Python · TensorFlow · Scikit-learn",
        "Rust · Leptos · WebAssembly Builder",
    ];
    let (display, set_display) = signal(roles[0].to_string());

    Effect::new(move |_| {
        if reduced_motion.get() {
            set_display.set(roles[0].to_string());
            return;
        }
        spawn_local(async move {
            let mut r_idx = 0_usize;
            loop {
                let target = roles[r_idx];
                let chars: Vec<char> = target.chars().collect();
                for len in 1..=chars.len() {
                    let slice: String = chars[..len].iter().collect();
                    set_display.set(slice);
                    gloo_timers::future::TimeoutFuture::new(42).await;
                }
                gloo_timers::future::TimeoutFuture::new(1700).await;
                for len in (0..chars.len()).rev() {
                    let slice: String = chars[..len].iter().collect();
                    set_display.set(slice);
                    gloo_timers::future::TimeoutFuture::new(20).await;
                }
                gloo_timers::future::TimeoutFuture::new(220).await;
                r_idx = (r_idx + 1) % roles.len();
            }
        });
    });

    view! {
        <div class="fluid-typewriter" aria-live="off">
            <span class="tw-text">{move || display.get()}</span>
            <span class="tw-caret" aria-hidden="true">"|"</span>
        </div>
    }
}

/// Fluid Morphing Liquid-Glass Portrait Sculpture with Spinning Iridescent Halo & 3D Floating Glass Chips.
#[component]
pub fn LiquidGlassHeroSculpture(reduced_motion: ReadSignal<bool>) -> impl IntoView {
    let (rx, set_rx) = signal(0.0_f64);
    let (ry, set_ry) = signal(0.0_f64);

    let on_move = move |ev: web_sys::MouseEvent| {
        if reduced_motion.get() {
            return;
        }
        if let Some(target) = ev.current_target() {
            if let Ok(el) = target.dyn_into::<web_sys::HtmlElement>() {
                let rect = el.get_bounding_client_rect();
                if rect.width() > 0.0 && rect.height() > 0.0 {
                    let nx = ((ev.client_x() as f64 - rect.left()) / rect.width()) * 2.0 - 1.0;
                    let ny = ((ev.client_y() as f64 - rect.top()) / rect.height()) * 2.0 - 1.0;
                    set_ry.set((nx * 9.0).clamp(-9.0, 9.0));
                    set_rx.set((-ny * 9.0).clamp(-9.0, 9.0));
                }
            }
        }
    };

    let on_leave = move |_| {
        set_rx.set(0.0);
        set_ry.set(0.0);
    };

    let tilt_style = move || {
        if reduced_motion.get() {
            "transform: none;".to_string()
        } else {
            format!(
                "transform: perspective(1100px) rotateX({:.2}deg) rotateY({:.2}deg);",
                rx.get(),
                ry.get()
            )
        }
    };

    view! {
        <div
            class="sculpture-stage"
            on:mousemove=on_move
            on:mouseleave=on_leave
        >
            // Spinning iridescent aurora halo behind portrait
            <div class="prismatic-aura-halo" aria-hidden="true"></div>
            <div class="prismatic-orbit-ring" aria-hidden="true"></div>

            <div class="sculpture-3d-body" style=tilt_style>
                <div class="liquid-portrait-shell">
                    <img
                        src="/images/waldi.jpg"
                        alt="Waldi Bahy Hanif Ramadhani"
                        class="liquid-portrait-img"
                        decoding="async"
                    />
                    <div class="liquid-portrait-sheen" aria-hidden="true"></div>
                </div>

                // Floating Frosted Glass Capsules at different 3D depths
                <div class="float-glass-chip chip-top-right">
                    <span class="chip-icon-dot dot-violet">{social_icon("brain")}</span>
                    <div>
                        <strong>"Asah 2026 Cohort"</strong>
                        <span>"Dicoding × GoTo Gen AI"</span>
                    </div>
                </div>

                <div class="float-glass-chip chip-bottom-left">
                    <span class="chip-icon-dot dot-cyan">{social_icon("cpu")}</span>
                    <div>
                        <strong>"Rust + WebAssembly"</strong>
                        <span>"60fps · ~215 KB Gzip"</span>
                    </div>
                </div>

                <div class="float-glass-chip chip-bottom-right">
                    <span class="chip-aksara" aria-hidden="true">"ꤰ"</span>
                    <div>
                        <strong>"Sleman ⇄ Lampung"</strong>
                        <span>"S1 Informatika UTY"</span>
                    </div>
                </div>
            </div>
        </div>
    }
}

/// Dual-Direction Infinite Kinetic Glass Marquee Ribbons (off-main-thread GPU animation).
#[component]
pub fn DualKineticMarquee() -> impl IntoView {
    let row_one = [
        ("Python & TensorFlow", "ꤰ", "pill-violet"),
        ("Generative AI · Asah 2026", "✦", "pill-rose"),
        ("REST API & Supabase RLS", "ꤱ", "pill-emerald"),
        ("Rust + Leptos WebAssembly", "✦", "pill-cyan"),
        ("Deep Learning & Computer Vision", "ꤲ", "pill-amber"),
        ("Universitas Teknologi Yogyakarta", "✦", "pill-indigo"),
    ];

    let row_two = [
        ("Scikit-learn Pipelines", "ꤳ", "pill-cyan"),
        ("Nemui Nyimah · Sakai Sambayan", "✦", "pill-amber"),
        ("AWS Cloud & Gen AI", "ꤴ", "pill-sky"),
        ("Java · PHP · Relational SQL", "✦", "pill-rose"),
        ("Network Routing & Systems", "ꤵ", "pill-violet"),
        ("5× Verified Dicoding Credentials", "✦", "pill-emerald"),
    ];

    view! {
        <div class="marquee-double-band" aria-hidden="true">
            <div class="marquee-track-wrap">
                <div class="marquee-track scroll-left">
                    {(0..2)
                        .flat_map(|_| row_one.iter())
                        .map(|(label, sym, tone)| {
                            view! {
                                <span class=format!("marquee-glass-pill {tone}")>
                                    <em class="m-sym">{*sym}</em>
                                    <span>{*label}</span>
                                </span>
                            }
                        })
                        .collect_view()}
                </div>
            </div>

            <div class="marquee-track-wrap">
                <div class="marquee-track scroll-right">
                    {(0..2)
                        .flat_map(|_| row_two.iter())
                        .map(|(label, sym, tone)| {
                            view! {
                                <span class=format!("marquee-glass-pill {tone}")>
                                    <em class="m-sym">{*sym}</em>
                                    <span>{*label}</span>
                                </span>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </div>
    }
}

/// Fluid Section Header with Gradient Eyebrow Pill & Flowing Aurora Accent Line.
#[component]
pub fn FluidSectionHeader(
    eyebrow: &'static str,
    tone: &'static str,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="fluid-sec-head reveal-on-scroll">
            <span class=format!("eyebrow-capsule capsule-{tone}")>{eyebrow}</span>
            <div class="sec-title-line">
                <h2>{children()}</h2>
                <div class="aurora-divider-line" aria-hidden="true"></div>
            </div>
        </div>
    }
}

/// Glassmorphic About Story + Live Colorful Metric Cards.
#[component]
pub fn AuroraAboutSection(
    lang: ReadSignal<Lang>,
    reduced_motion: ReadSignal<bool>,
) -> impl IntoView {
    view! {
        <div class="about-bento-layout">
            <SpotlightTiltCard extra_class="about-story-glass" stagger_ms=0 reduced_motion=reduced_motion>
                <span class="story-location">"SLEMAN, DI YOGYAKARTA · AKAR BUDAYA LAMPUNG"</span>
                <h3 class="story-headline">{move || get_copy(lang.get()).postcard_heading}</h3>
                <p class="story-para">{move || get_copy(lang.get()).postcard_p1}</p>
                <p class="story-para">{move || get_copy(lang.get()).postcard_p2}</p>

                <div class="story-badges">
                    <span class="soft-gradient-pill gp-violet">"S1 Informatika · UTY ('24)"</span>
                    <span class="soft-gradient-pill gp-rose">"Asah 2026 · Dicoding × GoTo"</span>
                    <span class="soft-gradient-pill gp-amber">"Lampung Heritage"</span>
                </div>
            </SpotlightTiltCard>

            <div class="about-metrics-col">
                <SpotlightTiltCard extra_class="metric-glass-card m-card-cyan" stagger_ms=60 reduced_motion=reduced_motion>
                    <span class="metric-gradient-num num-cyan">"3+"</span>
                    <strong>{move || get_copy(lang.get()).stat_1_label}</strong>
                    <p>"AI Recommender UMKM, ML Pipelines, & Rust WASM."</p>
                </SpotlightTiltCard>

                <SpotlightTiltCard extra_class="metric-glass-card m-card-violet" stagger_ms=120 reduced_motion=reduced_motion>
                    <span class="metric-gradient-num num-violet">"5"</span>
                    <strong>{move || get_copy(lang.get()).stat_2_label}</strong>
                    <p>"Python, AI, Machine Learning, Prompt Eng, & AWS Gen AI."</p>
                </SpotlightTiltCard>

                <SpotlightTiltCard extra_class="metric-glass-card m-card-amber" stagger_ms=180 reduced_motion=reduced_motion>
                    <span class="metric-gradient-num num-amber">"15"</span>
                    <strong>{move || get_copy(lang.get()).stat_3_label}</strong>
                    <p>"Python, TensorFlow, REST API, SQL, Supabase, Rust, WASM."</p>
                </SpotlightTiltCard>
            </div>
        </div>
    }
}

/// Interactive Flowing "Way" River Route Map + Scroll-Scrubbed Alternating River Timeline!
#[component]
pub fn InteractiveWayRiverJourney(
    lang: ReadSignal<Lang>,
    reduced_motion: ReadSignal<bool>,
    scroll_progress: ReadSignal<f64>,
) -> impl IntoView {
    #[derive(Clone, Copy)]
    struct Milestone {
        city: &'static str,
        period: &'static str,
        org: &'static str,
        role: &'static str,
        km: u32,
        x: f64,
        y: f64,
        tone: &'static str,
        summary: &'static str,
        highlights: [&'static str; 2],
    }

    let stops = [
        Milestone {
            city: "Bandar Lampung",
            period: "Akar Budaya",
            org: "Sang Bumi Ruwa Jurai",
            role: "Lampung Heritage & Early Computing",
            km: 0,
            x: 85.0,
            y: 128.0,
            tone: "amber",
            summary: "Tumbuh dengan nilai keterbukaan (Nemui Nyimah) dan gotong royong (Sakai Sambayan) sambil mulai mendalami jaringan komputer serta dasar pemrograman.",
            highlights: ["Filosofi Piil Pesenggiri", "Dasar Jaringan & Sistem"],
        },
        Milestone {
            city: "Yogyakarta",
            period: "Sep 2024 – Sekarang",
            org: "Universitas Teknologi Yogyakarta",
            role: "Mahasiswa S1 Informatika",
            km: 985,
            x: 310.0,
            y: 58.0,
            tone: "cyan",
            summary: "Merantau ke Sleman, DI Yogyakarta untuk menekuni rekayasa perangkat lunak, struktur data, basis data SQL, pemrograman Java & PHP, serta arsitektur REST API.",
            highlights: ["Back-End Java, PHP & SQL", "Routing & Konfigurasi Jaringan"],
        },
        Milestone {
            city: "Asah 2026",
            period: "Agu 2026 – Sekarang",
            org: "Asah led by Dicoding (GoTo)",
            role: "Generative AI Engineer Cohort",
            km: 1260,
            x: 545.0,
            y: 120.0,
            tone: "violet",
            summary: "Mengikuti kohort industri intensif Dicoding × GoTo: merakit sistem rekomendasi menu AI end-to-end, chatbot percakapan UMKM, dan pipeline klasifikasi/klasterisasi Python & TensorFlow.",
            highlights: ["AI Menu Recommender UMKM", "TensorFlow & Scikit-learn"],
        },
        Milestone {
            city: "Cloud & WASM",
            period: "2026 – Produksi",
            org: "Vercel Serverless × Supabase RLS",
            role: "Full-Stack Applied AI & Rust WASM",
            km: 1420,
            x: 755.0,
            y: 50.0,
            tone: "rose",
            summary: "Menghubungkan endpoint Gemini serverless berproteksi rate-limit hash IP di Supabase dengan antarmuka Rust/Leptos WebAssembly 60fps.",
            highlights: ["Rust + Leptos CSR", "Supabase Row-Level Security"],
        },
    ];

    let (active, set_active) = signal(2_usize);
    let (anim_t, set_anim_t) = signal(0.68_f64);

    let animate_to_stop = move |target_idx: usize| {
        set_active.set(target_idx);
        let goal = (target_idx as f64) / 3.0;
        if reduced_motion.get() {
            set_anim_t.set(goal);
            return;
        }
        let start = anim_t.get();
        spawn_local(async move {
            for step in 1..=22 {
                let p = (step as f64) / 22.0;
                let eased = 1.0 - (1.0 - p).powi(3);
                set_anim_t.set(start + (goal - start) * eased);
                gloo_timers::future::TimeoutFuture::new(20).await;
            }
        });
    };

    let replay_stream = move |_| {
        if reduced_motion.get() {
            set_active.set(3);
            set_anim_t.set(1.0);
            return;
        }
        set_anim_t.set(0.0);
        set_active.set(0);
        spawn_local(async move {
            for step in 1..=52 {
                let p = (step as f64) / 52.0;
                let eased = if p < 0.5 {
                    2.0 * p * p
                } else {
                    1.0 - (-2.0 * p + 2.0).powi(2) / 2.0
                };
                set_anim_t.set(eased);
                let idx = ((eased * 3.0).round() as usize).min(3);
                set_active.set(idx);
                gloo_timers::future::TimeoutFuture::new(26).await;
            }
        });
    };

    let vessel_pos = move || {
        let t = anim_t.get().clamp(0.0, 1.0) * 3.0;
        let seg = (t.floor() as usize).min(2);
        let lt = t - (seg as f64);
        let a = stops[seg];
        let b = stops[seg + 1];
        let x = a.x + (b.x - a.x) * lt;
        let arc = -(lt * (1.0 - lt)) * 40.0;
        let y = a.y + (b.y - a.y) * lt + arc;
        let km = (a.km as f64 + ((b.km - a.km) as f64) * lt).round() as u32;
        (x, y, km)
    };

    let spine_fill_style = move || {
        let local_fill = ((scroll_progress.get() - 0.12) / 0.32).clamp(0.15, 1.0);
        format!("transform: scaleY({local_fill:.3});")
    };

    view! {
        <div class="river-journey-wrap">
            <div class="glass-card stream-map-card reveal-on-scroll">
                <div class="stream-map-top">
                    <div class="stream-tabs" role="tablist">
                        {(0..4)
                            .map(|i| {
                                let city = stops[i].city;
                                view! {
                                    <button
                                        type="button"
                                        class="stream-pill-btn"
                                        class:is-active=move || active.get() == i
                                        on:click=move |_| animate_to_stop(i)
                                    >
                                        {city}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>

                    <div class="stream-controls">
                        <span class="km-aurora-badge">
                            {move || format!("{} {}", vessel_pos().2, get_copy(lang.get()).journey_km_unit)}
                        </span>
                        <button type="button" class="soft-action-btn" on:click=replay_stream>
                            {social_icon("spark")}
                            <span>{move || get_copy(lang.get()).journey_replay}</span>
                        </button>
                    </div>
                </div>

                <div class="stream-svg-box">
                    <svg class="stream-svg" viewBox="0 0 840 180" role="img" aria-label="Aliran perjalanan Bandar Lampung ke Yogyakarta dan Asah 2026">
                        <defs>
                            <linearGradient id="wayRiverGrad" x1="0" y1="0" x2="1" y2="0">
                                <stop offset="0%" stop-color="#F59E0B" />
                                <stop offset="35%" stop-color="#06B6D4" />
                                <stop offset="70%" stop-color="#8B5CF6" />
                                <stop offset="100%" stop-color="#EC4899" />
                            </linearGradient>
                        </defs>

                        <path
                            d="M 85 128 Q 198 42 310 58 Q 428 120 545 120 Q 650 52 755 50"
                            fill="none"
                            stroke="rgba(148, 163, 184, 0.25)"
                            stroke-width="6"
                            stroke-linecap="round"
                        />
                        <path
                            d="M 85 128 Q 198 42 310 58 Q 428 120 545 120 Q 650 52 755 50"
                            fill="none"
                            stroke="url(#wayRiverGrad)"
                            stroke-width="3.5"
                            stroke-linecap="round"
                            class="flowing-river-stroke"
                        />

                        {(0..4)
                            .map(|i| {
                                let s = stops[i];
                                view! {
                                    <g
                                        class="river-node-group"
                                        on:click=move |_| animate_to_stop(i)
                                    >
                                        <circle
                                            cx=s.x
                                            cy=s.y
                                            r=move || if active.get() == i { "15" } else { "9" }
                                            fill="url(#wayRiverGrad)"
                                            opacity=move || if active.get() == i { "0.32" } else { "0.16" }
                                        />
                                        <circle
                                            cx=s.x
                                            cy=s.y
                                            r="6"
                                            fill="#FFFFFF"
                                            stroke="#8B5CF6"
                                            stroke-width="2.5"
                                        />
                                        <text
                                            x=s.x
                                            y=s.y + 27.0
                                            text-anchor="middle"
                                            class="svg-city-label"
                                        >
                                            {s.city}
                                        </text>
                                    </g>
                                }
                            })
                            .collect_view()}

                        // Smooth glowing traveler orb + paper-plane gliding along the stream
                        <g transform=move || {
                            let (px, py, _) = vessel_pos();
                            format!("translate({px:.1}, {py:.1})")
                        }>
                            <circle cx="0" cy="0" r="16" fill="#8B5CF6" opacity="0.24" />
                            <circle cx="0" cy="0" r="9" fill="#EC4899" opacity="0.35" />
                            <polygon points="9,0 -6,-6 -3,0 -6,6" fill="#FFFFFF" stroke="#6366F1" stroke-width="1.4" />
                        </g>
                    </svg>
                </div>
            </div>

            // Alternating Left / Right Scroll-Scrubbed River Spine Timeline
            <div class="river-spine-timeline">
                <div class="river-spine-track" aria-hidden="true">
                    <div class="river-spine-fill" style=spine_fill_style></div>
                </div>

                {(0..4)
                    .map(|i| {
                        let s = stops[i];
                        let side_cls = if i % 2 == 0 { "timeline-slot is-left" } else { "timeline-slot is-right" };
                        view! {
                            <div class=side_cls on:click=move |_| animate_to_stop(i)>
                                <div class=format!("spine-gem gem-{}", s.tone) aria-hidden="true">
                                    <span>{format!("{:02}", i + 1)}</span>
                                </div>
                                <SpotlightTiltCard
                                    extra_class="timeline-glass-card"
                                    stagger_ms=i * 70
                                    reduced_motion=reduced_motion
                                >
                                    <div class="tl-meta-row">
                                        <span class=format!("tone-badge badge-{}", s.tone)>{s.period}</span>
                                        <span class="tl-km">{format!("{} · {} km", s.city, s.km)}</span>
                                    </div>
                                    <h3>{s.org}</h3>
                                    <p class="tl-role">{s.role}</p>
                                    <p class="tl-summary">{s.summary}</p>
                                    <div class="tl-highlights">
                                        {s.highlights
                                            .into_iter()
                                            .map(|h| view! { <span class="glass-mini-tag">{h}</span> })
                                            .collect_view()}
                                    </div>
                                </SpotlightTiltCard>
                            </div>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}

/// Colorful Tone-Graded Glass Tech Stack with Smooth Pill Filter & 3D Spotlight Hover.
#[component]
pub fn PrismaticStackShowcase(
    skills: ReadSignal<Vec<Skill>>,
    reduced_motion: ReadSignal<bool>,
) -> impl IntoView {
    let (filter, set_filter) = signal("All");

    let classify = |name: &str| -> (&'static str, &'static str) {
        let lower = name.to_lowercase();
        if lower.contains("python")
            || lower.contains("tensor")
            || lower.contains("deep")
            || lower.contains("vision")
            || lower.contains("scikit")
        {
            ("AI & Data", "Applied AI · Asah 2026")
        } else if lower.contains("java")
            || lower.contains("php")
            || lower.contains("api")
            || lower.contains("sql")
            || lower.contains("supabase")
        {
            ("Backend & SQL", "REST API & RLS DB")
        } else {
            ("Systems & Cloud", "WASM · AWS · Network")
        }
    };

    let count_for = move |cat: &'static str| -> usize {
        skills
            .get()
            .iter()
            .filter(|s| cat == "All" || classify(&s.name).0 == cat)
            .count()
    };

    let visible_skills = move || {
        let f = filter.get();
        skills
            .get()
            .into_iter()
            .filter(|s| f == "All" || classify(&s.name).0 == f)
            .collect::<Vec<_>>()
    };

    view! {
        <div class="prismatic-stack-wrap">
            <div class="glass-filter-bar reveal-on-scroll" role="tablist">
                {["All", "AI & Data", "Backend & SQL", "Systems & Cloud"]
                    .into_iter()
                    .map(|cat| {
                        view! {
                            <button
                                type="button"
                                class="glass-filter-tab"
                                class:is-active=move || filter.get() == cat
                                on:click=move |_| set_filter.set(cat)
                            >
                                <span>{cat}</span>
                                <span class="tab-badge">{move || count_for(cat)}</span>
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            <div class="prismatic-skills-grid">
                <For
                    each=move || visible_skills().into_iter().enumerate()
                    key=|(_, s)| s.name.clone()
                    children=move |(idx, skill)| {
                        let (cat, proof) = classify(&skill.name);
                        let (tone_cls, icon_svg) = skill_icon(&skill.name);
                        view! {
                            <SpotlightTiltCard
                                extra_class="prismatic-skill-item"
                                stagger_ms=(idx % 10) * 35
                                reduced_motion=reduced_motion
                            >
                                <div class="p-skill-row">
                                    <div class=format!("p-icon-orb {tone_cls}")>{icon_svg}</div>
                                    <div class="p-skill-text">
                                        <div class="p-skill-head">
                                            <h3>{skill.name}</h3>
                                            <span class="p-skill-cat">{cat}</span>
                                        </div>
                                        <span class="p-skill-proof">{proof}</span>
                                    </div>
                                </div>
                            </SpotlightTiltCard>
                        }
                    }
                />
            </div>
        </div>
    }
}

/// Flowing Multi-Color S-Wave Engineering Workflow (organic & colorful, zero stiff zig-zag boxes).
#[component]
pub fn FluidWaveWorkflow(reduced_motion: ReadSignal<bool>) -> impl IntoView {
    let stages = [
        (
            "01",
            "Architecture & RLS",
            "tone-cyan",
            "server",
            "Menyusun skema SQL, kebijakan Row-Level Security di Supabase, batas rate-limit per hash IP, dan kontrak JSON API di awal.",
        ),
        (
            "02",
            "Applied AI Modeling",
            "tone-violet",
            "brain",
            "Membersihkan dataset, melatih model klasifikasi/klasterisasi & recommender memakai Python, Scikit-learn, serta TensorFlow.",
        ),
        (
            "03",
            "Rust & WASM Motion",
            "tone-rose",
            "cpu",
            "Merakit antarmuka reaktif Leptos CSR berbundel ~215 KB gzip dengan animasi GPU 60fps dan dukungan reduced-motion.",
        ),
        (
            "04",
            "CI/CD & Edge Ship",
            "tone-amber",
            "send",
            "Otomasi pengujian serta build melalui GitHub Actions langsung ke Vercel Serverless tanpa membocorkan satu pun secret.",
        ),
    ];

    view! {
        <div class="wave-workflow-wrap">
            // Animated flowing multi-color sine wave ribbon connecting the 4 stages
            <svg class="workflow-wave-svg" viewBox="0 0 1100 110" preserveAspectRatio="none" aria-hidden="true">
                <defs>
                    <linearGradient id="wfRibbonGrad" x1="0" y1="0" x2="1" y2="0">
                        <stop offset="0%" stop-color="#06B6D4" />
                        <stop offset="35%" stop-color="#8B5CF6" />
                        <stop offset="68%" stop-color="#EC4899" />
                        <stop offset="100%" stop-color="#F59E0B" />
                    </linearGradient>
                </defs>
                <path
                    d="M 40 55 C 220 5, 340 105, 550 55 C 760 5, 880 105, 1060 55"
                    fill="none"
                    stroke="url(#wfRibbonGrad)"
                    stroke-width="3.5"
                    stroke-dasharray="10 8"
                    class="flowing-river-stroke"
                />
            </svg>

            <div class="wave-stages-grid">
                {stages
                    .into_iter()
                    .enumerate()
                    .map(|(idx, (num, title, tone, icon, desc))| {
                        view! {
                            <SpotlightTiltCard
                                extra_class="wf-glass-stage"
                                stagger_ms=idx * 65
                                reduced_motion=reduced_motion
                            >
                                <div class="wf-stage-top">
                                    <div class=format!("p-icon-orb {tone}")>{social_icon(icon)}</div>
                                    <span class="wf-big-step">{num}</span>
                                </div>
                                <h3>{title}</h3>
                                <p>{desc}</p>
                            </SpotlightTiltCard>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}

/// Colorful 3D-Tilting Featured Projects Gallery with Multi-Stop Aurora Cover Artworks.
#[component]
pub fn ColorfulProjectsGallery(
    projects: ReadSignal<Vec<Project>>,
    lang: ReadSignal<Lang>,
    reduced_motion: ReadSignal<bool>,
) -> impl IntoView {
    let (cat_filter, set_cat_filter) = signal("All");

    let proj_cat = |p: &Project| -> &'static str {
        if p.id.contains("porto") || p.tags.iter().any(|t| t.to_lowercase().contains("rust")) {
            "Rust & WASM"
        } else {
            "Applied AI"
        }
    };

    let count_cat = move |c: &'static str| -> usize {
        projects
            .get()
            .iter()
            .filter(|p| c == "All" || proj_cat(p) == c)
            .count()
    };

    let filtered = move || {
        let c = cat_filter.get();
        projects
            .get()
            .into_iter()
            .filter(|p| c == "All" || proj_cat(p) == c)
            .collect::<Vec<_>>()
    };

    view! {
        <div>
            <div class="glass-filter-bar reveal-on-scroll" role="tablist">
                {["All", "Applied AI", "Rust & WASM"]
                    .into_iter()
                    .map(|c| {
                        view! {
                            <button
                                type="button"
                                class="glass-filter-tab"
                                class:is-active=move || cat_filter.get() == c
                                on:click=move |_| set_cat_filter.set(c)
                            >
                                <span>{c}</span>
                                <span class="tab-badge">{move || count_cat(c)}</span>
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            <div class="aurora-projects-grid">
                <For
                    each=move || filtered().into_iter().enumerate()
                    key=|(_, p)| p.id.clone()
                    children=move |(idx, project)| {
                        view! {
                            <AuroraProjectCard
                                index=idx
                                project=project
                                lang=lang
                                reduced_motion=reduced_motion
                            />
                        }
                    }
                />
            </div>
        </div>
    }
}

#[component]
fn AuroraProjectCard(
    index: usize,
    project: Project,
    lang: ReadSignal<Lang>,
    reduced_motion: ReadSignal<bool>,
) -> impl IntoView {
    let (expanded, set_expanded) = signal(true);
    let img_url = project.image_path.as_deref().and_then(public_asset_url);
    let schematic = project_schematic(&project.id);
    let category_badge = if project.id.contains("porto") {
        ("Systems & WASM", "badge-amber")
    } else if project.id.contains("umkm") {
        ("Gen AI · Asah 2026", "badge-violet")
    } else {
        ("Machine Learning", "badge-cyan")
    };
    let year_str = project
        .year
        .map(|y| y.to_string())
        .unwrap_or_else(|| "2026".to_string());
    let alt_text = format!("Ilustrasi proyek {}", project.title);

    view! {
        <SpotlightTiltCard
            extra_class="aurora-proj-card"
            stagger_ms=index * 75
            reduced_motion=reduced_motion
        >
            <div class="aurora-proj-visual">
                {match img_url {
                    Some(src) => view! {
                        <img src=src alt=alt_text class="proj-art-svg" loading="lazy" decoding="async" />
                    }.into_any(),
                    None => schematic.into_any(),
                }}
            </div>

            <div class="aurora-proj-content">
                <div class="proj-meta-bar">
                    <span class=format!("tone-badge {}", category_badge.1)>{category_badge.0}</span>
                    <div class="proj-meta-right">
                        <span class="proj-year">{year_str}</span>
                        {project.needs_review.then(|| {
                            view! {
                                <span class="cultural-tag">
                                    {move || get_copy(lang.get()).project_needs_review}
                                </span>
                            }
                        })}
                    </div>
                </div>

                <h3>{project.title}</h3>

                <Show when=move || expanded.get()>
                    <p class="proj-desc">{project.summary.clone()}</p>
                </Show>

                <ul class="proj-chip-list" aria-label="Teknologi proyek">
                    {project
                        .tags
                        .into_iter()
                        .map(|t| view! { <li class="glass-mini-tag">{t}</li> })
                        .collect_view()}
                </ul>

                <button
                    type="button"
                    class="soft-action-btn"
                    on:click=move |_| set_expanded.update(|v| *v = !*v)
                >
                    {move || {
                        if expanded.get() {
                            get_copy(lang.get()).project_hide
                        } else {
                            get_copy(lang.get()).project_inspect
                        }
                    }}
                </button>
            </div>
        </SpotlightTiltCard>
    }
}

/// Full-Color Interactive 3D Prismatic Polyhedron & Flowing 3D Torus Knot Canvas!
#[component]
pub fn Prismatic3DLabCard(
    reduced_motion: ReadSignal<bool>,
    pointer_x: ReadSignal<f64>,
    pointer_y: ReadSignal<f64>,
    scroll_progress: ReadSignal<f64>,
) -> impl IntoView {
    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();
    let (shape_mode, set_shape_mode) = signal(0_u8);

    Effect::new(move |_| {
        if reduced_motion.get() {
            return;
        }
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        let Some(win) = web_sys::window() else {
            return;
        };
        canvas.set_width(440);
        canvas.set_height(350);

        let Ok(Some(ctx_obj)) = canvas.get_context("2d") else {
            return;
        };
        let Ok(ctx) = ctx_obj.dyn_into::<web_sys::CanvasRenderingContext2d>() else {
            return;
        };

        let phi = (1.0 + 5.0_f64.sqrt()) / 2.0;
        let ico_raw: [(f64, f64, f64); 12] = [
            (-1.0, phi, 0.0), (1.0, phi, 0.0), (-1.0, -phi, 0.0), (1.0, -phi, 0.0),
            (0.0, -1.0, phi), (0.0, 1.0, phi), (0.0, -1.0, -phi), (0.0, 1.0, -phi),
            (phi, 0.0, -1.0), (phi, 0.0, 1.0), (-phi, 0.0, -1.0), (-phi, 0.0, 1.0),
        ];
        let ico_verts: Vec<(f64, f64, f64)> = ico_raw
            .iter()
            .map(|(x, y, z)| {
                let l = (x * x + y * y + z * z).sqrt();
                (x / l, y / l, z / l)
            })
            .collect();
        let ico_edges: [(usize, usize); 30] = [
            (0, 11), (0, 5), (0, 1), (0, 7), (0, 10),
            (1, 5), (5, 11), (11, 10), (10, 7), (7, 1),
            (3, 9), (3, 4), (3, 2), (3, 6), (3, 8),
            (4, 9), (2, 4), (6, 2), (8, 6), (9, 8),
            (4, 5), (2, 11), (6, 10), (8, 7), (9, 1),
            (5, 9), (11, 4), (10, 2), (7, 6), (1, 8),
        ];
        let ico_faces: [(usize, usize, usize); 8] = [
            (0, 11, 5), (0, 5, 1), (0, 1, 7), (0, 7, 10),
            (3, 9, 4), (3, 4, 2), (3, 2, 6), (3, 6, 8),
        ];

        // 3D Trefoil / Torus Knot curve points
        let knot_pts: Vec<(f64, f64, f64)> = (0..96)
            .map(|i| {
                let u = (i as f64 / 96.0) * std::f64::consts::TAU;
                let r = 0.72 + 0.32 * (3.0 * u).cos();
                (
                    r * (2.0 * u).cos(),
                    r * (2.0 * u).sin(),
                    0.38 * (3.0 * u).sin(),
                )
            })
            .collect();

        let palette = ["#06B6D4", "#8B5CF6", "#EC4899", "#F59E0B", "#10B981"];

        let mut angle = 0.0_f64;
        let raf_cb: std::rc::Rc<std::cell::RefCell<Option<Closure<dyn FnMut()>>>> =
            std::rc::Rc::new(std::cell::RefCell::new(None));
        let raf_clone = raf_cb.clone();
        let win_clone = win.clone();

        *raf_cb.borrow_mut() = Some(Closure::new(move || {
            if !canvas.is_connected() || reduced_motion.get_untracked() {
                return;
            }
            angle += 0.015;
            ctx.clear_rect(0.0, 0.0, 440.0, 350.0);

            let cx = 220.0;
            let cy = 175.0;
            let sp = scroll_progress.get_untracked();
            let px = (pointer_x.get_untracked() / 1200.0 - 0.5).clamp(-0.7, 0.7);
            let py = (pointer_y.get_untracked() / 800.0 - 0.5).clamp(-0.7, 0.7);

            let ax = angle * 0.75 + py * 1.45 + sp * 3.8;
            let ay = angle + px * 1.7 + sp * 4.8;

            let project = |(x, y, z): (f64, f64, f64), rad: f64| -> (f64, f64, f64) {
                let y1 = y * ax.cos() - z * ax.sin();
                let z1 = y * ax.sin() + z * ax.cos();
                let x2 = x * ay.cos() + z1 * ay.sin();
                let z2 = -x * ay.sin() + z1 * ay.cos();
                let fov = 3.6;
                let s = fov / (fov + z2 + 1.8);
                (cx + x2 * rad * s, cy + y1 * rad * s, z2)
            };

            if shape_mode.get_untracked() == 1 {
                // Colorful 3D Torus Knot Ribbon
                let pts: Vec<(f64, f64, f64)> = knot_pts
                    .iter()
                    .map(|&v| project(v, 132.0))
                    .collect();
                for i in 0..pts.len() {
                    let next = (i + 1) % pts.len();
                    let col = palette[i % palette.len()];
                    ctx.set_stroke_style_str(col);
                    ctx.set_line_width(3.4);
                    ctx.begin_path();
                    ctx.move_to(pts[i].0, pts[i].1);
                    ctx.line_to(pts[next].0, pts[next].1);
                    ctx.stroke();

                    if i % 8 == 0 {
                        ctx.set_fill_style_str("#FFFFFF");
                        ctx.begin_path();
                        let _ = ctx.arc(pts[i].0, pts[i].1, 3.8, 0.0, std::f64::consts::TAU);
                        ctx.fill();
                    }
                }
            } else {
                // Prismatic Translucent Icosahedron + Dual Color Rings
                let pts: Vec<(f64, f64, f64)> = ico_verts
                    .iter()
                    .map(|&v| project(v, 130.0))
                    .collect();

                for (fi, &(a, b, c)) in ico_faces.iter().enumerate() {
                    let fill = match fi % 4 {
                        0 => "rgba(6, 182, 212, 0.12)",
                        1 => "rgba(139, 92, 246, 0.13)",
                        2 => "rgba(236, 72, 153, 0.12)",
                        _ => "rgba(245, 158, 11, 0.12)",
                    };
                    ctx.set_fill_style_str(fill);
                    ctx.begin_path();
                    ctx.move_to(pts[a].0, pts[a].1);
                    ctx.line_to(pts[b].0, pts[b].1);
                    ctx.line_to(pts[c].0, pts[c].1);
                    ctx.close_path();
                    ctx.fill();
                }

                ctx.set_line_width(1.75);
                for (ei, &(a, b)) in ico_edges.iter().enumerate() {
                    ctx.set_stroke_style_str(palette[ei % palette.len()]);
                    ctx.begin_path();
                    ctx.move_to(pts[a].0, pts[a].1);
                    ctx.line_to(pts[b].0, pts[b].1);
                    ctx.stroke();
                }

                for (vi, &(x, y, z)) in pts.iter().enumerate() {
                    let r = (2.8 + (1.0 - z).max(0.0) * 2.0).clamp(2.4, 5.4);
                    ctx.set_fill_style_str(palette[vi % palette.len()]);
                    ctx.begin_path();
                    let _ = ctx.arc(x, y, r, 0.0, std::f64::consts::TAU);
                    ctx.fill();
                }

                // Orbiting aurora halo ring
                ctx.set_stroke_style_str("rgba(139, 92, 246, 0.55)");
                ctx.set_line_width(1.5);
                ctx.begin_path();
                for step in 0..=36 {
                    let a = (step as f64 / 36.0) * std::f64::consts::TAU;
                    let (rx, ry, _) = project((a.cos() * 1.45, a.sin() * 0.65, a.sin() * 1.1), 128.0);
                    if step == 0 {
                        ctx.move_to(rx, ry);
                    } else {
                        ctx.line_to(rx, ry);
                    }
                }
                ctx.stroke();
            }

            if let Some(cb) = raf_clone.borrow().as_ref() {
                let _ = win_clone.request_animation_frame(cb.as_ref().unchecked_ref());
            }
        }));

        if let Some(cb) = raf_cb.borrow().as_ref() {
            let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
        };
    });

    view! {
        <div class="glass-card lab-glass-panel reveal-on-scroll">
            <div class="panel-top-bar">
                <div>
                    <span class="mini-gradient-kicker">"RUST / WASM · 60FPS PRISMATIC 3D"</span>
                    <h3>"Interactive 3D Prismatic Sculpture"</h3>
                </div>
                <div class="soft-pill-switch">
                    <button
                        type="button"
                        class="switch-opt"
                        class:is-active=move || shape_mode.get() == 0
                        on:click=move |_| set_shape_mode.set(0)
                    >
                        "Prism Crystal"
                    </button>
                    <button
                        type="button"
                        class="switch-opt"
                        class:is-active=move || shape_mode.get() == 1
                        on:click=move |_| set_shape_mode.set(1)
                    >
                        "3D Torus Knot"
                    </button>
                </div>
            </div>
            <p class="panel-caption">"Gerakkan kursor atau scroll halaman untuk memutar geometri 3D berwarna secara real-time."</p>
            <div class="prism-canvas-box">
                <Show
                    when=move || !reduced_motion.get()
                    fallback=move || view! {
                        <div class="reduced-3d-notice">
                            <span class="big-aksara">"ꤰ"</span>
                            <p>"Mode Lite aktif (animasi 3D dihentikan sementara)"</p>
                        </div>
                    }
                >
                    <canvas node_ref=canvas_ref class="prism-canvas" aria-hidden="true"></canvas>
                </Show>
            </div>
        </div>
    }
}

/// Interactive Aksara Lampung ↔ UTF-8 Byte Transcoder in Frosted Glass.
#[component]
pub fn AksaraByteLab(lang: ReadSignal<Lang>) -> impl IntoView {
    let (selected, set_selected) = signal::<Vec<usize>>(vec![6, 4, 0]);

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
            .map(|i| format!("{} ({})", AKSARA_LAMPUNG[i].latin, AKSARA_LAMPUNG[i].codepoint))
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
        <div class="glass-card lab-glass-panel reveal-on-scroll">
            <div class="panel-top-bar">
                <div>
                    <span class="mini-gradient-kicker">"UNICODE U+A930..U+A942 · needs_review"</span>
                    <h3>{move || get_copy(lang.get()).lab_title}</h3>
                </div>
                <button
                    type="button"
                    class="soft-action-btn"
                    on:click=move |_| set_selected.set(Vec::new())
                >
                    {move || get_copy(lang.get()).lab_clear}
                </button>
            </div>
            <p class="panel-caption">{move || get_copy(lang.get()).lab_desc}</p>

            <div class="preset-chips-row">
                <button type="button" class="soft-chip" on:click=move |_| set_selected.set(vec![6, 4, 0])>
                    "Ta · Ba · Ka"
                </button>
                <button type="button" class="soft-chip" on:click=move |_| set_selected.set(vec![14, 5, 3, 2])>
                    "La · Ma · Pa · Nga"
                </button>
                <button type="button" class="soft-chip" on:click=move |_| set_selected.set(vec![16, 0, 12])>
                    "Sa · Ka · Ya"
                </button>
            </div>

            <div class="aksara-key-grid">
                {AKSARA_LAMPUNG
                    .iter()
                    .enumerate()
                    .map(|(idx, item)| {
                        view! {
                            <button
                                type="button"
                                class="aksara-glass-key"
                                on:click=move |_| {
                                    set_selected.update(|list| {
                                        if list.len() >= 9 {
                                            list.remove(0);
                                        }
                                        list.push(idx);
                                    });
                                }
                            >
                                <span class="ak-glyph">{item.glyph}</span>
                                <span class="ak-latin">{item.latin}</span>
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            <div class="utf8-glass-console">
                <div class="console-aksara">
                    {move || {
                        let s = combined_glyphs();
                        if s.is_empty() { "—".to_string() } else { s }
                    }}
                </div>
                <div class="console-codepoints">
                    {move || {
                        let s = combined_latin();
                        if s.is_empty() { "Pilih aksara di atas".to_string() } else { s }
                    }}
                </div>
                <code class="console-hex">
                    {move || {
                        let h = combined_hex();
                        if h.is_empty() { "UTF-8 HEX: --".to_string() } else { format!("UTF-8 HEX: {h}") }
                    }}
                </code>
            </div>
        </div>
    }
}

/// Verified Dicoding Credentials Grid with Smooth Frosted Glass Modal & Escape Support.
#[component]
pub fn CredentialsGridWithModal(
    lang: ReadSignal<Lang>,
    reduced_motion: ReadSignal<bool>,
) -> impl IntoView {
    let (active_cert, set_active_cert) = signal::<Option<&'static CertRecord>>(None);

    Effect::new(move |_| {
        let Some(win) = web_sys::window() else {
            return;
        };
        let key_cb = Closure::<dyn Fn(web_sys::KeyboardEvent)>::new(move |ev: web_sys::KeyboardEvent| {
            if ev.key() == "Escape" {
                set_active_cert.set(None);
            }
        });
        let _ = win.add_event_listener_with_callback("keydown", key_cb.as_ref().unchecked_ref());
        key_cb.forget();
    });

    let tones = ["badge-amber", "badge-violet", "badge-cyan", "badge-rose", "badge-emerald"];

    view! {
        <div>
            <div class="aurora-certs-grid">
                {CERTIFICATIONS
                    .iter()
                    .enumerate()
                    .map(|(idx, cert)| {
                        let badge_tone = tones[idx % tones.len()];
                        view! {
                            <SpotlightTiltCard
                                extra_class="aurora-cert-card"
                                stagger_ms=idx * 55
                                reduced_motion=reduced_motion
                            >
                                <div class="cert-card-top">
                                    <span class=format!("tone-badge {badge_tone}")>{cert.code}</span>
                                    <span class="cert-period">{cert.year}</span>
                                </div>
                                <h3>{cert.title}</h3>
                                <p class="cert-org">"Dicoding Indonesia"</p>
                                <div class="cert-card-foot">
                                    <span class="cert-track-name">{cert.track}</span>
                                    <button
                                        type="button"
                                        class="soft-action-btn"
                                        on:click=move |_| set_active_cert.set(Some(cert))
                                    >
                                        {move || get_copy(lang.get()).cert_inspect}
                                    </button>
                                </div>
                            </SpotlightTiltCard>
                        }
                    })
                    .collect_view()}
            </div>

            <div
                class="glass-modal-backdrop"
                class:is-open={move || active_cert.get().is_some()}
                role="dialog"
                aria-modal="true"
                aria-hidden={move || active_cert.get().is_none().to_string()}
                on:click=move |_| set_active_cert.set(None)
            >
                <div
                    class="glass-modal-dialog"
                    on:click=move |ev| ev.stop_propagation()
                >
                    <div class="cert-card-top">
                        <span class="tone-badge badge-violet">
                            {move || active_cert.get().map(|c| c.code).unwrap_or("")}
                        </span>
                        <span class="cert-period">
                            {move || active_cert.get().map(|c| c.year).unwrap_or("")}
                        </span>
                    </div>
                    <h3>{move || active_cert.get().map(|c| c.title).unwrap_or("")}</h3>
                    <p class="cert-org">"Dicoding Indonesia · Verified Curriculum"</p>
                    <p class="modal-scope-body">
                        {move || active_cert.get().map(|c| c.scope).unwrap_or("")}
                    </p>
                    <button
                        type="button"
                        class="aurora-btn btn-primary"
                        on:click=move |_| set_active_cert.set(None)
                    >
                        {move || get_copy(lang.get()).project_hide}
                    </button>
                </div>
            </div>
        </div>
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

/// Serverless AI Assistant (/api/chat) & Lampung Pantun (/api/pantun) in Frosted Prismatic Glass.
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
        <div class="dual-glass-grid">
            <div class="glass-card api-glass-panel reveal-on-scroll">
                <div class="panel-top-bar">
                    <h3>{move || get_copy(lang.get()).chat_title}</h3>
                    <span class="tone-badge badge-cyan">{move || format!("POST /api/chat · {}", lang.get().label())}</span>
                </div>
                <p class="panel-caption">{move || get_copy(lang.get()).chat_notice}</p>

                <div class="glass-chat-log" role="log" aria-live="polite">
                    <Show
                        when=move || !messages.get().is_empty()
                        fallback=move || {
                            view! {
                                <div class="chat-empty-prompt">
                                    <p>{move || get_copy(lang.get()).chat_empty}</p>
                                    <div class="prompt-suggestions">
                                        <button
                                            type="button"
                                            class="soft-chip"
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
                                            class="soft-chip"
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
                                    <div class=if is_user { "chat-pill-msg msg-user" } else { "chat-pill-msg msg-bot" }>
                                        <p>{turn.content}</p>
                                    </div>
                                }
                            }
                        />
                    </Show>
                    <Show when=move || chat_loading.get()>
                        <p class="loading-pulse">{move || get_copy(lang.get()).chat_thinking}</p>
                    </Show>
                </div>

                {move || {
                    chat_error.get().map(|err| {
                        view! { <p class="glass-alert is-err" role="alert">{err}</p> }
                    })
                }}

                <form class="glass-inline-form" on:submit=on_chat_submit>
                    <div class="counted-input-wrap">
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
                        <span class="live-char-count">{move || format!("{}/500", chat_input.get().chars().count())}</span>
                    </div>
                    <button
                        type="submit"
                        class="aurora-btn btn-primary"
                        disabled=move || chat_loading.get() || chat_input.get().trim().is_empty()
                    >
                        <span>{move || get_copy(lang.get()).chat_send}</span>
                        {social_icon("send")}
                    </button>
                </form>
            </div>

            <div class="glass-card api-glass-panel reveal-on-scroll">
                <div class="panel-top-bar">
                    <h3>{move || get_copy(lang.get()).pantun_title}</h3>
                    <span class="cultural-tag">"needs_review"</span>
                </div>
                <p class="panel-caption">{move || get_copy(lang.get()).pantun_subtitle}</p>

                <div class="preset-chips-row">
                    {["Kopi Lampung", "Python AI", "Way Kambas"]
                        .into_iter()
                        .map(|preset| {
                            view! {
                                <button
                                    type="button"
                                    class="soft-chip"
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

                <form class="glass-inline-form" on:submit=on_pantun_submit>
                    <div class="counted-input-wrap">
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
                        <span class="live-char-count">{move || format!("{}/60", topic.get().chars().count())}</span>
                    </div>
                    <button
                        type="submit"
                        class="aurora-btn btn-warm"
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
                        view! { <p class="glass-alert is-err" role="alert">{err}</p> }
                    })
                }}

                {move || {
                    pantun_result.get().map(|res| {
                        view! {
                            <blockquote class="glass-pantun-card">
                                {res
                                    .pantun
                                    .into_iter()
                                    .map(|line| view! { <p class="p-verse-line">{line}</p> })
                                    .collect_view()}
                                {res.needs_review.then(|| {
                                    view! {
                                        <footer class="p-verse-note">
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

/// Frosted Glass Contact Form & Public Guestbook.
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
                    <p class="glass-alert is-ok">
                        {move || get_copy(lang.get()).supabase_unconfigured}
                    </p>
                }
            })}

            <div class="dual-glass-grid">
                <form class="glass-card glass-form-stack reveal-on-scroll" on:submit=on_contact>
                    <h3>{move || get_copy(lang.get()).contact_title}</h3>

                    <div class="glass-field">
                        <label for="ct-name">{move || get_copy(lang.get()).guestbook_name}</label>
                        <input
                            id="ct-name"
                            type="text"
                            maxlength="100"
                            required
                            placeholder="Nama lengkap"
                            prop:value=move || ct_name.get()
                            on:input=move |ev| set_ct_name.set(event_target_value(&ev))
                            disabled=!configured
                        />
                    </div>

                    <div class="glass-field">
                        <label for="ct-email">{move || get_copy(lang.get()).contact_email}</label>
                        <input
                            id="ct-email"
                            type="email"
                            maxlength="254"
                            required
                            placeholder="nama@perusahaan.com"
                            prop:value=move || ct_email.get()
                            on:input=move |ev| set_ct_email.set(event_target_value(&ev))
                            disabled=!configured
                        />
                    </div>

                    <div class="glass-field">
                        <div class="field-head-row">
                            <label for="ct-msg">{move || get_copy(lang.get()).contact_message}</label>
                            <span class="live-char-count">{move || format!("{}/1000", ct_msg.get().chars().count())}</span>
                        </div>
                        <textarea
                            id="ct-msg"
                            rows="4"
                            maxlength="1000"
                            required
                            placeholder=move || get_copy(lang.get()).contact_message
                            prop:value=move || ct_msg.get()
                            on:input=move |ev| set_ct_msg.set(event_target_value(&ev))
                            disabled=!configured
                        ></textarea>
                    </div>

                    <button type="submit" class="aurora-btn btn-primary btn-block" disabled=move || !configured || ct_busy.get()>
                        <span>{move || get_copy(lang.get()).contact_submit}</span>
                        {social_icon("send")}
                    </button>

                    {move || match ct_status.get() {
                        Some(Ok(msg)) => Some(view! { <p class="glass-alert is-ok">{msg}</p> }.into_any()),
                        Some(Err(err)) => Some(view! { <p class="glass-alert is-err" role="alert">{err}</p> }.into_any()),
                        None => None,
                    }}
                </form>

                <div class="side-glass-col">
                    <form class="glass-card glass-form-stack reveal-on-scroll" on:submit=on_guestbook>
                        <h3>{move || get_copy(lang.get()).guestbook_title}</h3>

                        <div class="glass-field">
                            <label for="gb-name">{move || get_copy(lang.get()).guestbook_name}</label>
                            <input
                                id="gb-name"
                                type="text"
                                maxlength="100"
                                required
                                placeholder="Nama / Kota"
                                prop:value=move || gb_name.get()
                                on:input=move |ev| set_gb_name.set(event_target_value(&ev))
                                disabled=!configured
                            />
                        </div>

                        <div class="glass-field">
                            <div class="field-head-row">
                                <label for="gb-msg">{move || get_copy(lang.get()).guestbook_message}</label>
                                <span class="live-char-count">{move || format!("{}/500", gb_msg.get().chars().count())}</span>
                            </div>
                            <textarea
                                id="gb-msg"
                                rows="2"
                                maxlength="500"
                                required
                                placeholder="Tabik pun! Salam kenal..."
                                prop:value=move || gb_msg.get()
                                on:input=move |ev| set_gb_msg.set(event_target_value(&ev))
                                disabled=!configured
                            ></textarea>
                        </div>

                        <button type="submit" class="aurora-btn btn-warm btn-block" disabled=move || !configured || gb_busy.get()>
                            {move || get_copy(lang.get()).guestbook_submit}
                        </button>

                        {move || match gb_status.get() {
                            Some(Ok(msg)) => Some(view! { <p class="glass-alert is-ok">{msg}</p> }.into_any()),
                            Some(Err(err)) => Some(view! { <p class="glass-alert is-err" role="alert">{err}</p> }.into_any()),
                            None => None,
                        }}
                    </form>

                    <div class="glass-card social-glass-list reveal-on-scroll">
                        <a href="https://github.com/WaldiBahyHanif" target="_blank" rel="noopener noreferrer" class="social-glass-item">
                            <span class="p-icon-orb tone-violet">{social_icon("github")}</span>
                            <div>
                                <strong>"github.com/WaldiBahyHanif"</strong>
                                <span>"Source Code & Open Projects"</span>
                            </div>
                        </a>
                        <a href="https://www.linkedin.com/in/waldi-bahy" target="_blank" rel="noopener noreferrer" class="social-glass-item">
                            <span class="p-icon-orb tone-cyan">{social_icon("linkedin")}</span>
                            <div>
                                <strong>"linkedin.com/in/waldi-bahy"</strong>
                                <span>"Professional Network"</span>
                            </div>
                        </a>
                        <a href="mailto:waldibahyhaniframadhani@gmail.com" class="social-glass-item">
                            <span class="p-icon-orb tone-rose">{social_icon("mail")}</span>
                            <div>
                                <strong>"waldibahyhaniframadhani@gmail.com"</strong>
                                <span>"Direct Email"</span>
                            </div>
                        </a>
                    </div>
                </div>
            </div>
        </div>
    }
}
