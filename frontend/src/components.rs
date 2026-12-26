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

/// Interactive "Wipe the Tapis Frost Glass" Canvas Preloader (enjuen signature).
/// Allows tactile mouse/pointer wiping on a 2D canvas, has an instant Skip button,
/// and gently auto-opens after 2.3s so visitors and automated checks never get stuck.
#[component]
pub fn FrostWipePreloader(
    done: ReadSignal<bool>,
    set_done: WriteSignal<bool>,
    lang: ReadSignal<Lang>,
    reduced_motion: ReadSignal<bool>,
) -> impl IntoView {
    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();
    let (wipes, set_wipes) = signal(0_u32);

    Effect::new(move |_| {
        if reduced_motion.get() {
            set_done.set(true);
            return;
        }

        if let Some(canvas) = canvas_ref.get() {
            let win = web_sys::window();
            let w = win
                .as_ref()
                .and_then(|w| w.inner_width().ok())
                .and_then(|v| v.as_f64())
                .unwrap_or(1280.0) as u32;
            let h = win
                .as_ref()
                .and_then(|w| w.inner_height().ok())
                .and_then(|v| v.as_f64())
                .unwrap_or(800.0) as u32;
            canvas.set_width(w.max(320));
            canvas.set_height(h.max(480));

            if let Ok(Some(ctx_obj)) = canvas.get_context("2d") {
                if let Ok(ctx) = ctx_obj.dyn_into::<web_sys::CanvasRenderingContext2d>() {
                    let fw = w as f64;
                    let fh = h as f64;
                    ctx.set_fill_style_str("rgba(13, 19, 33, 0.92)");
                    ctx.fill_rect(0.0, 0.0, fw, fh);

                    // Draw crystalline Lampung Tapis geometric corner threads
                    ctx.set_stroke_style_str("rgba(245, 183, 49, 0.28)");
                    ctx.set_line_width(1.4);
                    for i in 0..10 {
                        let off = (i as f64) * 34.0;
                        ctx.begin_path();
                        ctx.move_to(0.0, off);
                        ctx.line_to(off * 1.4, 0.0);
                        ctx.move_to(fw, fh - off);
                        ctx.line_to(fw - off * 1.4, fh);
                        ctx.stroke();
                    }
                }
            }
        }

        spawn_local(async move {
            gloo_timers::future::TimeoutFuture::new(2200).await;
            set_done.set(true);
        });
    });

    let on_wipe = move |ev: web_sys::MouseEvent| {
        if done.get() {
            return;
        }
        if let Some(canvas) = canvas_ref.get() {
            if let Ok(Some(ctx_obj)) = canvas.get_context("2d") {
                if let Ok(ctx) = ctx_obj.dyn_into::<web_sys::CanvasRenderingContext2d>() {
                    let _ = ctx.set_global_composite_operation("destination-out");
                    ctx.begin_path();
                    let _ = ctx.arc(
                        ev.client_x() as f64,
                        ev.client_y() as f64,
                        56.0,
                        0.0,
                        std::f64::consts::TAU,
                    );
                    ctx.fill();
                }
            }
        }
        let next = wipes.get() + 1;
        set_wipes.set(next);
        if next > 20 {
            set_done.set(true);
        }
    };

    view! {
        <div
            class="frost-preloader"
            class:is-done=move || done.get()
            aria-hidden=move || done.get().to_string()
            on:mousemove=on_wipe
            on:click=move |_| set_done.set(true)
        >
            <canvas node_ref=canvas_ref class="frost-canvas"></canvas>
            <div class="frost-center-copy">
                <span class="frost-aksara" aria-hidden="true">"ꤰ · ꤱ · ꤲ"</span>
                <p class="frost-title">"Waldi Bahy Hanif Ramadhani"</p>
                <span class="frost-sub">{move || get_copy(lang.get()).preloader_hint}</span>
            </div>
            <button
                type="button"
                class="frost-skip-btn"
                on:click=move |ev| {
                    ev.stop_propagation();
                    set_done.set(true);
                }
            >
                {move || get_copy(lang.get()).preloader_skip}
            </button>
        </div>
    }
}

/// Kinetic Section Heading with Scroll-Linked Outlined Watermark + Extending Rule (enjuen x zaki).
#[component]
pub fn KineticSectionHeading(
    watermark: &'static str,
    accent: &'static str,
    scroll_progress: ReadSignal<f64>,
    reduced_motion: ReadSignal<bool>,
    children: Children,
) -> impl IntoView {
    let wm_style = move || {
        if reduced_motion.get() {
            "transform: translate3d(0, 0, 0);".to_string()
        } else {
            let shift = (scroll_progress.get() - 0.45) * 84.0;
            format!("transform: translate3d({shift:.1}px, 0, 0);")
        }
    };

    view! {
        <div class="kinetic-heading-wrap reveal-on-scroll">
            <span class="kinetic-watermark" style=wm_style aria-hidden="true">
                {watermark}
            </span>
            <div class="kinetic-fg-row">
                <div class="kinetic-title-stack">
                    <h2>{children()}</h2>
                    <span class=format!("kinetic-underline accent-{accent}") aria-hidden="true"></span>
                </div>
                <div class="kinetic-rule" aria-hidden="true"></div>
            </div>
        </div>
    }
}

/// Character-by-character Typewriter Role Indicator (enjuen hero signature).
#[component]
pub fn LiveTypewriterRole(reduced_motion: ReadSignal<bool>) -> impl IntoView {
    let roles = [
        "Generative AI Engineer · Asah 2026",
        "Back-End & REST API Architect",
        "Python · TensorFlow · Rust WASM",
        "Informatics Undergraduate · UTY",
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
                    gloo_timers::future::TimeoutFuture::new(48).await;
                }
                gloo_timers::future::TimeoutFuture::new(1650).await;
                for len in (0..chars.len()).rev() {
                    let slice: String = chars[..len].iter().collect();
                    set_display.set(slice);
                    gloo_timers::future::TimeoutFuture::new(24).await;
                }
                gloo_timers::future::TimeoutFuture::new(220).await;
                r_idx = (r_idx + 1) % roles.len();
            }
        });
    });

    view! {
        <div class="typewriter-line" aria-live="off">
            <span class="typewriter-text">{move || display.get()}</span>
            <span class="typewriter-cursor" aria-hidden="true">"|"</span>
        </div>
    }
}

/// Interactive "Shake Me" Tapis Snowglobe / Portal Dome Hero Centerpiece (enjuen hero signature)
/// with live 60fps swirling golden sparks canvas + 4 orbiting tactile SVG badges!
#[component]
pub fn HeroTapisSnowglobe(
    lang: ReadSignal<Lang>,
    reduced_motion: ReadSignal<bool>,
) -> impl IntoView {
    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();
    let (shaking, set_shaking) = signal(false);
    let (shake_energy, set_shake_energy) = signal(0.0_f64);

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
        canvas.set_width(320);
        canvas.set_height(320);

        let Ok(Some(ctx_obj)) = canvas.get_context("2d") else {
            return;
        };
        let Ok(ctx) = ctx_obj.dyn_into::<web_sys::CanvasRenderingContext2d>() else {
            return;
        };

        #[derive(Clone, Copy)]
        struct Spark {
            x: f64,
            y: f64,
            vx: f64,
            vy: f64,
            r: f64,
            kind: u8,
            phase: f64,
        }

        let mut sparks: Vec<Spark> = (0..32)
            .map(|i| {
                let fi = i as f64;
                Spark {
                    x: ((fi * 73.0) % 280.0) + 20.0,
                    y: ((fi * 47.0) % 280.0) + 20.0,
                    vx: ((fi % 5.0) - 2.0) * 0.18,
                    vy: 0.45 + (fi % 4.0) * 0.22,
                    r: 1.8 + (fi % 3.0) * 1.1,
                    kind: (i % 3) as u8,
                    phase: fi * 0.7,
                }
            })
            .collect();

        let mut tick = 0.0_f64;
        let raf_cb: std::rc::Rc<std::cell::RefCell<Option<Closure<dyn FnMut()>>>> =
            std::rc::Rc::new(std::cell::RefCell::new(None));
        let raf_clone = raf_cb.clone();
        let win_clone = win.clone();

        *raf_cb.borrow_mut() = Some(Closure::new(move || {
            if !canvas.is_connected() || reduced_motion.get_untracked() {
                return;
            }
            tick += 0.035;
            ctx.clear_rect(0.0, 0.0, 320.0, 320.0);

            let boost = shake_energy.get_untracked();
            if boost > 0.02 {
                set_shake_energy.set((boost * 0.94).max(0.0));
            }

            for s in sparks.iter_mut() {
                let swirl_x = (tick + s.phase).sin() * (0.45 + boost * 3.4);
                let swirl_y = if boost > 0.2 {
                    ((tick * 1.7 + s.phase).cos()) * boost * 3.2
                } else {
                    s.vy
                };
                s.x += s.vx + swirl_x;
                s.y += swirl_y;

                if s.y > 305.0 {
                    s.y = 14.0;
                    s.x = ((s.x + 67.0) % 270.0) + 25.0;
                }
                if s.y < 10.0 {
                    s.y = 295.0;
                }
                if s.x > 305.0 {
                    s.x = 18.0;
                }
                if s.x < 15.0 {
                    s.x = 298.0;
                }

                let color = match s.kind {
                    0 => "rgba(245, 183, 49, 0.88)",
                    1 => "rgba(16, 185, 129, 0.85)",
                    _ => "rgba(248, 250, 252, 0.8)",
                };
                ctx.set_fill_style_str(color);
                ctx.begin_path();
                let _ = ctx.arc(s.x, s.y, s.r + boost * 0.9, 0.0, std::f64::consts::TAU);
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

    let trigger_shake = move |_| {
        set_shake_energy.set(1.8);
        set_shaking.set(true);
        spawn_local(async move {
            gloo_timers::future::TimeoutFuture::new(520).await;
            set_shaking.set(false);
        });
    };

    view! {
        <div class="dome-stage">
            <div class="dome-orbit-ring ring-outer" aria-hidden="true"></div>
            <div class="dome-orbit-ring ring-inner" aria-hidden="true"></div>

            <div class="dome-globe-wrap" class:is-shaking=move || shaking.get()>
                <div class="dome-glass-sphere">
                    <img
                        src="/images/waldi.jpg"
                        alt="Waldi Bahy Hanif Ramadhani"
                        class="dome-portrait-img"
                        decoding="async"
                    />
                    <div class="dome-moonlit-tint" aria-hidden="true"></div>
                    <Show when=move || !reduced_motion.get()>
                        <canvas node_ref=canvas_ref class="dome-sparks-canvas" aria-hidden="true"></canvas>
                    </Show>
                    <div class="dome-glass-glare" aria-hidden="true"></div>
                </div>

                <div class="dome-pedestal">
                    <button
                        type="button"
                        class="shake-dome-btn"
                        on:click=trigger_shake
                    >
                        {social_icon("spark")}
                        <span>{move || get_copy(lang.get()).shake_btn}</span>
                    </button>
                </div>
            </div>

            // 4 Orbiting Neo-Brutalist Square Tech Tiles (enjuen style!)
            <div class="orbit-tile tile-tr" title="Applied AI & Deep Learning">
                {social_icon("brain")}
            </div>
            <div class="orbit-tile tile-mr" title="Back-End & REST API">
                {social_icon("server")}
            </div>
            <div class="orbit-tile tile-bl" title="Computer Vision & ML">
                {social_icon("eye")}
            </div>
            <div class="orbit-tile tile-tl" title="Rust & WebAssembly">
                {social_icon("cpu")}
            </div>
        </div>
    }
}

/// "Pos Tapis" Air-Mail Style Postcard About Section + Live Count-Up Telemetry (enjuen signature).
#[component]
pub fn TapisPostcardAbout(lang: ReadSignal<Lang>) -> impl IntoView {
    view! {
        <div class="postcard-wrap reveal-on-scroll">
            <div class="tapis-airmail-stripes" aria-hidden="true"></div>
            <div class="postcard-body">
                <div class="postcard-top-row">
                    <div>
                        <span class="mono-kicker">"WALDI BAHY HANIF RAMADHANI · SLEMAN, DI YOGYAKARTA"</span>
                        <h3 class="postcard-title">{move || get_copy(lang.get()).postcard_heading}</h3>
                    </div>
                    <div class="tapis-stamp" aria-hidden="true">
                        <span class="stamp-glyph">"ꤰ"</span>
                        <span class="stamp-label">{move || get_copy(lang.get()).postcard_stamp}</span>
                    </div>
                </div>

                <div class="postcard-prose">
                    <p>{move || get_copy(lang.get()).postcard_p1}</p>
                    <p>{move || get_copy(lang.get()).postcard_p2}</p>
                </div>

                <div class="postcard-pills">
                    <span class="neo-tag tag-emerald">"S1 Informatika · UTY (2024 – Present)"</span>
                    <span class="neo-tag tag-gold">"Asah 2026 · Dicoding × GoTo Cohort"</span>
                    <span class="neo-tag tag-crimson">"Lampung Cultural Roots"</span>
                </div>

                <div class="telemetry-row">
                    <div class="telemetry-box">
                        <strong class="telemetry-num">"3+"</strong>
                        <span>{move || get_copy(lang.get()).stat_1_label}</span>
                    </div>
                    <div class="telemetry-box">
                        <strong class="telemetry-num">"5"</strong>
                        <span>{move || get_copy(lang.get()).stat_2_label}</span>
                    </div>
                    <div class="telemetry-box">
                        <strong class="telemetry-num">"15"</strong>
                        <span>{move || get_copy(lang.get()).stat_3_label}</span>
                    </div>
                </div>
            </div>
        </div>
    }
}

/// Interactive Flight / Way Route Map with Animated Moving Vessel & Live KM Counter
/// PLUS Spacious Vertical Scroll Milestone Cards (enjuen Educational Journey signature!).
#[component]
pub fn WayFlightJourney(
    lang: ReadSignal<Lang>,
    reduced_motion: ReadSignal<bool>,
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
            y: 132.0,
            summary: "Tumbuh dengan nilai keterbukaan (Nemui Nyimah) dan kerja bersama (Sakai Sambayan) sambil mulai mengutak-atik jaringan komputer serta logika pemrograman dasar.",
            highlights: ["Filosofi Piil Pesenggiri", "Dasar Jaringan & Sistem"],
        },
        Milestone {
            city: "Yogyakarta",
            period: "Sep 2024 – Sekarang",
            org: "Universitas Teknologi Yogyakarta",
            role: "Mahasiswa S1 Informatika",
            km: 985,
            x: 310.0,
            y: 62.0,
            summary: "Merantau ke Sleman, DI Yogyakarta untuk mendalami rekayasa perangkat lunak, struktur data, perancangan SQL, pemrograman berorientasi objek dengan Java & PHP, serta arsitektur REST API.",
            highlights: ["Back-End Java, PHP & SQL", "Routing & Konfigurasi Jaringan"],
        },
        Milestone {
            city: "Asah 2026",
            period: "Agu 2026 – Sekarang",
            org: "Asah led by Dicoding (GoTo)",
            role: "Generative AI Engineer Cohort",
            km: 1260,
            x: 545.0,
            y: 118.0,
            summary: "Terpilih mengikuti kohort intensif industri kolaborasi Dicoding dan GoTo. Merancang sistem rekomendasi menu AI end-to-end, chatbot percakapan UMKM, serta pipeline klasifikasi dan klasterisasi Python/TensorFlow.",
            highlights: ["AI Menu Recommender UMKM", "TensorFlow & Scikit-learn Pipelines"],
        },
        Milestone {
            city: "Cloud & WASM",
            period: "2026 – Produksi",
            org: "Vercel Edge × Supabase RLS",
            role: "Full-Stack Applied AI & Rust WASM",
            km: 1420,
            x: 755.0,
            y: 48.0,
            summary: "Mengintegrasikan model Gemini serverless yang dilindungi rate-limit berbasis hash IP di Supabase dengan antarmuka Rust/Leptos WebAssembly berukuran 165 KB.",
            highlights: ["Rust + Leptos CSR (165 KB)", "Supabase Row-Level Security"],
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
            for step in 1..=20 {
                let p = (step as f64) / 20.0;
                let eased = 1.0 - (1.0 - p).powi(3);
                set_anim_t.set(start + (goal - start) * eased);
                gloo_timers::future::TimeoutFuture::new(22).await;
            }
        });
    };

    let replay_flight = move |_| {
        if reduced_motion.get() {
            set_active.set(3);
            set_anim_t.set(1.0);
            return;
        }
        set_anim_t.set(0.0);
        set_active.set(0);
        spawn_local(async move {
            for step in 1..=48 {
                let p = (step as f64) / 48.0;
                let eased = if p < 0.5 {
                    2.0 * p * p
                } else {
                    1.0 - (-2.0 * p + 2.0).powi(2) / 2.0
                };
                set_anim_t.set(eased);
                let idx = ((eased * 3.0).round() as usize).min(3);
                set_active.set(idx);
                gloo_timers::future::TimeoutFuture::new(28).await;
            }
        });
    };

    // Piecewise interpolation across the 4 stops so the plane smoothly tracks the route
    let plane_pos = move || {
        let t = anim_t.get().clamp(0.0, 1.0) * 3.0;
        let seg = (t.floor() as usize).min(2);
        let lt = t - (seg as f64);
        let a = stops[seg];
        let b = stops[seg + 1];
        let x = a.x + (b.x - a.x) * lt;
        let arc = -(lt * (1.0 - lt)) * 42.0;
        let y = a.y + (b.y - a.y) * lt + arc;
        let km = (a.km as f64 + ((b.km - a.km) as f64) * lt).round() as u32;
        (x, y, km)
    };

    view! {
        <div class="journey-suite">
            <div class="flight-board reveal-on-scroll">
                <div class="flight-board-top">
                    <div class="city-pills" role="tablist" aria-label="Titik perjalanan">
                        {(0..4)
                            .map(|i| {
                                let city = stops[i].city;
                                view! {
                                    <button
                                        type="button"
                                        class="city-pill"
                                        class:is-active=move || active.get() == i
                                        on:click=move |_| animate_to_stop(i)
                                    >
                                        {city}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>

                    <div class="flight-telemetry">
                        <span class="km-counter">
                            {move || format!("{} {}", plane_pos().2, get_copy(lang.get()).journey_km_unit)}
                        </span>
                        <button type="button" class="replay-btn" on:click=replay_flight>
                            {move || get_copy(lang.get()).journey_replay}
                        </button>
                    </div>
                </div>

                <div class="flight-svg-wrap">
                    <svg class="flight-svg" viewBox="0 0 840 185" role="img" aria-label="Rute perjalanan Bandar Lampung ke Yogyakarta dan Asah 2026">
                        <path
                            d="M 85 132 Q 198 46 310 62 Q 428 118 545 118 Q 650 52 755 48"
                            fill="none"
                            stroke="rgba(148, 163, 184, 0.24)"
                            stroke-width="2.5"
                            stroke-dasharray="7 7"
                        />
                        <path
                            d="M 85 132 Q 198 46 310 62 Q 428 118 545 118 Q 650 52 755 48"
                            fill="none"
                            stroke="#F5B731"
                            stroke-width="3"
                            class="flight-active-curve"
                        />

                        {(0..4)
                            .map(|i| {
                                let s = stops[i];
                                view! {
                                    <g
                                        class="flight-stop-node"
                                        on:click=move |_| animate_to_stop(i)
                                    >
                                        <circle
                                            cx=s.x
                                            cy=s.y
                                            r=move || if active.get() == i { "14" } else { "8" }
                                            fill=move || if active.get() == i { "rgba(16,185,129,0.25)" } else { "rgba(245,183,49,0.16)" }
                                        />
                                        <circle
                                            cx=s.x
                                            cy=s.y
                                            r="5.5"
                                            fill=move || if active.get() == i { "#10B981" } else { "#F5B731" }
                                            stroke="#090D16"
                                            stroke-width="2"
                                        />
                                        <text
                                            x=s.x
                                            y=s.y + 28.0
                                            text-anchor="middle"
                                            fill="#E2E8F0"
                                            font-size="11.5"
                                            font-family="JetBrains Mono, monospace"
                                        >
                                            {s.city}
                                        </text>
                                    </g>
                                }
                            })
                            .collect_view()}

                        // Moving flight plane marker
                        <g transform=move || {
                            let (px, py, _) = plane_pos();
                            format!("translate({px:.1}, {py:.1})")
                        }>
                            <circle cx="0" cy="0" r="13" fill="#10B981" opacity="0.28" />
                            <polygon points="9,0 -6,-6 -3,0 -6,6" fill="#10B981" stroke="#F8FAFC" stroke-width="1.2" />
                        </g>
                    </svg>
                </div>
            </div>

            // Spacious vertical timeline cards so scrolling down feels rich, long, and structured
            <div class="milestone-timeline">
                {(0..4)
                    .map(|i| {
                        let s = stops[i];
                        view! {
                            <article
                                class="milestone-card reveal-on-scroll"
                                class:is-highlighted=move || active.get() == i
                                style=format!("--stagger: {}ms;", i * 65)
                                on:click=move |_| animate_to_stop(i)
                            >
                                <div class="milestone-rail-dot" aria-hidden="true">
                                    <span>{format!("{:02}", i + 1)}</span>
                                </div>
                                <div class="milestone-content">
                                    <div class="milestone-meta">
                                        <span class="period-pill">{s.period}</span>
                                        <span class="city-tag">{format!("{} · {} km", s.city, s.km)}</span>
                                    </div>
                                    <h3>{s.org}</h3>
                                    <p class="milestone-role">{s.role}</p>
                                    <p class="milestone-desc">{s.summary}</p>
                                    <div class="milestone-chips">
                                        {s.highlights
                                            .into_iter()
                                            .map(|h| view! { <span class="mini-chip">{h}</span> })
                                            .collect_view()}
                                    </div>
                                </div>
                            </article>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}

/// Filterable Tech Stack with Neo-Brutalist Count Pills & Crisp SVG Icons (enjuen + zaki fusion).
#[component]
pub fn FilterableIconStack(skills: ReadSignal<Vec<Skill>>) -> impl IntoView {
    let (filter, set_filter) = signal("All");

    let classify = |name: &str| -> (&'static str, &'static str) {
        let lower = name.to_lowercase();
        if lower.contains("python")
            || lower.contains("tensor")
            || lower.contains("deep")
            || lower.contains("vision")
            || lower.contains("scikit")
        {
            ("AI & Data", "2 pipelines · 3 certs")
        } else if lower.contains("java")
            || lower.contains("php")
            || lower.contains("api")
            || lower.contains("sql")
            || lower.contains("supabase")
        {
            ("Backend & SQL", "REST & RLS production")
        } else {
            ("Systems & Cloud", "WASM · AWS · Net")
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
        <div class="stack-block reveal-on-scroll">
            <div class="neo-filter-bar" role="tablist" aria-label="Filter kategori teknologi">
                {["All", "AI & Data", "Backend & SQL", "Systems & Cloud"]
                    .into_iter()
                    .map(|cat| {
                        view! {
                            <button
                                type="button"
                                class="neo-filter-pill"
                                class:is-active=move || filter.get() == cat
                                on:click=move |_| set_filter.set(cat)
                            >
                                <span>{cat}</span>
                                <span class="pill-count">{move || count_for(cat)}</span>
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            <div class="icon-stack-grid">
                <For
                    each=move || visible_skills().into_iter().enumerate()
                    key=|(_, s)| s.name.clone()
                    children=move |(idx, skill)| {
                        let (cat, proof) = classify(&skill.name);
                        let icon_view = skill_icon(&skill.name);
                        view! {
                            <div
                                class="icon-skill-card"
                                style=format!("--stagger: {}ms;", (idx % 10) * 40)
                            >
                                <div class="skill-icon-box">{icon_view}</div>
                                <div class="skill-card-copy">
                                    <div class="skill-title-row">
                                        <h3>{skill.name}</h3>
                                        <span class="skill-mini-cat">{cat}</span>
                                    </div>
                                    <span class="skill-proof">{proof}</span>
                                </div>
                            </div>
                        }
                    }
                />
            </div>
        </div>
    }
}

/// Exact Zaki-Style Alternating Zig-Zag "How I Work" Cards with Animated 90-Degree Dashed SVG Connectors!
#[component]
pub fn ZigZagHowIWork() -> impl IntoView {
    struct StepSpec {
        phase: &'static str,
        num_title: &'static str,
        desc: &'static str,
        icon: &'static str,
        align_right: bool,
    }

    let steps = [
        StepSpec {
            phase: "Discovery",
            num_title: "1 - Scope, Contract & RLS Schema",
            desc: "Menetapkan kontrak JSON request/response, batas karakter, aturan rate-limit per IP hash, dan kebijakan Row-Level Security di PostgreSQL/Supabase sebelum menulis satu baris UI.",
            icon: "server",
            align_right: false,
        },
        StepSpec {
            phase: "Modeling",
            num_title: "2 - Data Cleaning & ML Pipeline",
            desc: "Membersihkan data mentah, melatih serta menguji metrik model klasifikasi, klasterisasi, atau recommender dengan Python, Scikit-learn, dan TensorFlow agar tidak berhenti di notebook.",
            icon: "brain",
            align_right: true,
        },
        StepSpec {
            phase: "Frontend",
            num_title: "3 - Rust / WebAssembly Interface",
            desc: "Membangun antarmuka reaktif memakai Leptos CSR dan Trunk yang dikompilasi ke binary WASM ~165 KB dengan animasi GPU transform/opacity 60fps.",
            icon: "cpu",
            align_right: false,
        },
        StepSpec {
            phase: "Delivery",
            num_title: "4 - CI/CD & Rate-Limited Edge",
            desc: "Otomasi build lewat GitHub Actions ke Vercel Serverless, pengujian endpoint /api/chat serta /api/pantun, dan verifikasi fallback aksesibilitas reduced-motion.",
            icon: "send",
            align_right: true,
        },
    ];

    view! {
        <div class="zigzag-workflow">
            {steps
                .into_iter()
                .enumerate()
                .map(|(idx, step)| {
                    let has_next = idx < 3;
                    let to_right = !step.align_right;
                    view! {
                        <div class="wf-stage-block">
                            <div class=if step.align_right { "wf-row is-right" } else { "wf-row is-left" }>
                                <article class="wf-card reveal-on-scroll">
                                    <div class="wf-vertical-badge">
                                        <span>{step.phase}</span>
                                    </div>
                                    <div class="wf-card-main">
                                        <div class="wf-card-header">
                                            <span class="wf-icon-circle">{social_icon(step.icon)}</span>
                                            <h3>{step.num_title}</h3>
                                        </div>
                                        <div class="wf-dotted-rule" aria-hidden="true"></div>
                                        <p>{step.desc}</p>
                                    </div>
                                </article>
                            </div>

                            {has_next.then(|| {
                                view! {
                                    <div class="wf-elbow-wrap" aria-hidden="true">
                                        {if to_right {
                                            view! {
                                                <svg class="wf-elbow-svg" viewBox="0 0 600 92" fill="none">
                                                    <path
                                                        d="M 210 8 L 430 8 Q 454 8 454 32 L 454 78"
                                                        stroke="rgba(245, 183, 49, 0.55)"
                                                        stroke-width="2"
                                                        stroke-dasharray="7 7"
                                                        class="wf-flowing-dash"
                                                    />
                                                    <polygon points="454,88 448,76 460,76" fill="#F5B731" />
                                                </svg>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <svg class="wf-elbow-svg" viewBox="0 0 600 92" fill="none">
                                                    <path
                                                        d="M 390 8 L 170 8 Q 146 8 146 32 L 146 78"
                                                        stroke="rgba(16, 185, 129, 0.55)"
                                                        stroke-width="2"
                                                        stroke-dasharray="7 7"
                                                        class="wf-flowing-dash"
                                                    />
                                                    <polygon points="146,88 140,76 152,76" fill="#10B981" />
                                                </svg>
                                            }.into_any()
                                        }}
                                    </div>
                                }
                            })}
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}

/// Filterable Featured Projects with Custom Architectural SVG Covers & Neo-Brutalist Cards (enjuen + zaki).
#[component]
pub fn ShowcaseProjectsSection(
    projects: ReadSignal<Vec<Project>>,
    lang: ReadSignal<Lang>,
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
        <div class="projects-suite">
            <div class="neo-filter-bar reveal-on-scroll" role="tablist">
                {["All", "Applied AI", "Rust & WASM"]
                    .into_iter()
                    .map(|c| {
                        view! {
                            <button
                                type="button"
                                class="neo-filter-pill"
                                class:is-active=move || cat_filter.get() == c
                                on:click=move |_| set_cat_filter.set(c)
                            >
                                <span>{c}</span>
                                <span class="pill-count">{move || count_cat(c)}</span>
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            <div class="showcase-projects-grid">
                <For
                    each=move || filtered().into_iter().enumerate()
                    key=|(_, p)| p.id.clone()
                    children=move |(idx, project)| {
                        view! { <ProjectShowcaseCard index=idx project=project lang=lang /> }
                    }
                />
            </div>
        </div>
    }
}

#[component]
fn ProjectShowcaseCard(
    index: usize,
    project: Project,
    lang: ReadSignal<Lang>,
) -> impl IntoView {
    let (expanded, set_expanded) = signal(true);
    let img_url = project.image_path.as_deref().and_then(public_asset_url);
    let schematic = project_schematic(&project.id);
    let category_badge = if project.id.contains("porto") {
        "Systems & WASM"
    } else if project.id.contains("umkm") {
        "Generative AI · Asah 2026"
    } else {
        "Machine Learning"
    };
    let year_str = project
        .year
        .map(|y| y.to_string())
        .unwrap_or_else(|| "2026".to_string());
    let alt_text = format!("Ilustrasi proyek {}", project.title);

    view! {
        <article
            class="showcase-project-card reveal-on-scroll"
            style=format!("--stagger: {}ms;", index * 70)
        >
            <div class="proj-card-banner">
                <div class="proj-banner-meta">
                    <span class="proj-cat-chip">{category_badge}</span>
                    <span class="proj-index-num">{format!("{:02}", index + 1)}</span>
                </div>
                {match img_url {
                    Some(src) => view! {
                        <img src=src alt=alt_text class="proj-cover-img" loading="lazy" decoding="async" />
                    }.into_any(),
                    None => schematic.into_any(),
                }}
            </div>

            <div class="proj-card-body">
                <div class="proj-year-row">
                    <span class="mono-year">{year_str}</span>
                    {project.needs_review.then(|| {
                        view! {
                            <span class="review-pill">
                                {move || get_copy(lang.get()).project_needs_review}
                            </span>
                        }
                    })}
                </div>

                <h3>{project.title}</h3>

                <Show when=move || expanded.get()>
                    <p class="proj-summary">{project.summary.clone()}</p>
                </Show>

                <ul class="proj-tags" aria-label="Teknologi yang digunakan">
                    {project
                        .tags
                        .into_iter()
                        .map(|t| view! { <li class="proj-tag">{t}</li> })
                        .collect_view()}
                </ul>

                <button
                    type="button"
                    class="proj-toggle-btn"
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
        </article>
    }
}

/// Interactive 3D Polyhedron Lattice (Mode-Switchable + Pointer/Scroll Reactive) + Had Lampung Transcoder.
#[component]
pub fn Interactive3DCrystalCard(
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
        canvas.set_width(420);
        canvas.set_height(360);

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

        let diamond_verts: [(f64, f64, f64); 6] = [
            (0.0, 1.35, 0.0),
            (0.0, -1.35, 0.0),
            (1.0, 0.0, 0.0),
            (-1.0, 0.0, 0.0),
            (0.0, 0.0, 1.0),
            (0.0, 0.0, -1.0),
        ];
        let diamond_edges: [(usize, usize); 12] = [
            (0, 2), (0, 3), (0, 4), (0, 5),
            (1, 2), (1, 3), (1, 4), (1, 5),
            (2, 4), (4, 3), (3, 5), (5, 2),
        ];

        let ring_pts: Vec<(f64, f64, f64)> = (0..32)
            .map(|i| {
                let a = (i as f64 / 32.0) * std::f64::consts::TAU;
                (a.cos() * 1.42, a.sin() * 1.42, 0.0)
            })
            .collect();

        let mut angle = 0.0_f64;
        let raf_cb: std::rc::Rc<std::cell::RefCell<Option<Closure<dyn FnMut()>>>> =
            std::rc::Rc::new(std::cell::RefCell::new(None));
        let raf_clone = raf_cb.clone();
        let win_clone = win.clone();

        *raf_cb.borrow_mut() = Some(Closure::new(move || {
            if !canvas.is_connected() || reduced_motion.get_untracked() {
                return;
            }
            angle += 0.012;
            ctx.clear_rect(0.0, 0.0, 420.0, 360.0);

            let cx = 210.0;
            let cy = 180.0;
            let sp = scroll_progress.get_untracked();
            let px = (pointer_x.get_untracked() / 1200.0 - 0.5).clamp(-0.65, 0.65);
            let py = (pointer_y.get_untracked() / 800.0 - 0.5).clamp(-0.65, 0.65);

            let ax = angle * 0.72 + py * 1.3 + sp * 3.4;
            let ay = angle + px * 1.55 + sp * 4.6;
            let mode = shape_mode.get_untracked();

            let project = |(x, y, z): (f64, f64, f64), rad: f64| -> (f64, f64, f64) {
                let y1 = y * ax.cos() - z * ax.sin();
                let z1 = y * ax.sin() + z * ax.cos();
                let x2 = x * ay.cos() + z1 * ay.sin();
                let z2 = -x * ay.sin() + z1 * ay.cos();
                let fov = 3.8;
                let s = fov / (fov + z2 + 1.8);
                (cx + x2 * rad * s, cy + y1 * rad * s, z2)
            };

            if mode == 1 {
                let pts: Vec<(f64, f64, f64)> = diamond_verts
                    .iter()
                    .map(|&v| project(v, 132.0))
                    .collect();
                ctx.set_line_width(2.0);
                for &(a, b) in diamond_edges.iter() {
                    ctx.set_stroke_style_str("rgba(245, 183, 49, 0.85)");
                    ctx.begin_path();
                    ctx.move_to(pts[a].0, pts[a].1);
                    ctx.line_to(pts[b].0, pts[b].1);
                    ctx.stroke();
                }
                for &(x, y, _) in pts.iter() {
                    ctx.set_fill_style_str("#F43F5E");
                    ctx.begin_path();
                    let _ = ctx.arc(x, y, 4.5, 0.0, std::f64::consts::TAU);
                    ctx.fill();
                }
            } else {
                let pts: Vec<(f64, f64, f64)> = ico_verts
                    .iter()
                    .map(|&v| project(v, 136.0))
                    .collect();
                ctx.set_line_width(1.4);
                for &(a, b) in ico_edges.iter() {
                    let depth = ((pts[a].2 + pts[b].2) * 0.5 + 1.2) / 2.4;
                    let alpha = (0.2 + (1.0 - depth).clamp(0.0, 1.0) * 0.72).clamp(0.18, 0.9);
                    ctx.set_stroke_style_str(&format!("rgba(245, 183, 49, {alpha:.2})"));
                    ctx.begin_path();
                    ctx.move_to(pts[a].0, pts[a].1);
                    ctx.line_to(pts[b].0, pts[b].1);
                    ctx.stroke();
                }
                for (i, &(x, y, z)) in pts.iter().enumerate() {
                    let r = (2.4 + (1.0 - z).max(0.0) * 1.8).clamp(2.0, 4.8);
                    ctx.set_fill_style_str(if i % 3 == 0 { "#F43F5E" } else { "#10B981" });
                    ctx.begin_path();
                    let _ = ctx.arc(x, y, r, 0.0, std::f64::consts::TAU);
                    ctx.fill();
                }
            }

            // Dual orbital rings
            ctx.set_line_width(1.2);
            ctx.set_stroke_style_str("rgba(16, 185, 129, 0.55)");
            ctx.begin_path();
            for (idx, &p) in ring_pts.iter().enumerate() {
                let (rx, ry, _) = project((p.0, p.1 * 0.52, p.1 * 0.85), 134.0);
                if idx == 0 {
                    ctx.move_to(rx, ry);
                } else {
                    ctx.line_to(rx, ry);
                }
            }
            ctx.close_path();
            ctx.stroke();

            if let Some(cb) = raf_clone.borrow().as_ref() {
                let _ = win_clone.request_animation_frame(cb.as_ref().unchecked_ref());
            }
        }));

        if let Some(cb) = raf_cb.borrow().as_ref() {
            let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
        };
    });

    view! {
        <div class="neo-panel canvas-panel reveal-on-scroll">
            <div class="panel-head-row">
                <div>
                    <span class="mono-kicker">"RUST / WASM · 60FPS 3D PROJECTION"</span>
                    <h3>"Tapis Crystal 3D Lattice"</h3>
                </div>
                <div class="mini-mode-tabs">
                    <button
                        type="button"
                        class="mode-chip"
                        class:is-active=move || shape_mode.get() == 0
                        on:click=move |_| set_shape_mode.set(0)
                    >
                        "Icosahedron"
                    </button>
                    <button
                        type="button"
                        class="mode-chip"
                        class:is-active=move || shape_mode.get() == 1
                        on:click=move |_| set_shape_mode.set(1)
                    >
                        "Tapis Diamond"
                    </button>
                </div>
            </div>
            <p class="panel-sub">"Gerakkan kursor atau scroll halaman untuk mengubah sudut rotasi 3D secara langsung."</p>
            <div class="canvas-stage-box">
                <Show
                    when=move || !reduced_motion.get()
                    fallback=move || view! {
                        <div class="reduced-3d-fallback">
                            <span class="fallback-glyph">"ꤰ"</span>
                            <p>"Mode Gerak Ringan aktif (3D statis)"</p>
                        </div>
                    }
                >
                    <canvas node_ref=canvas_ref class="wasm-3d-canvas" aria-hidden="true"></canvas>
                </Show>
            </div>
        </div>
    }
}

/// Interactive Aksara Lampung ↔ UTF-8 Byte Lab with Word Presets.
#[component]
pub fn AksaraByteLab(lang: ReadSignal<Lang>) -> impl IntoView {
    let (selected, set_selected) = signal::<Vec<usize>>(vec![6, 4, 0]); // ta-ba-ka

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
        <div class="neo-panel lab-panel reveal-on-scroll">
            <div class="panel-head-row">
                <div>
                    <span class="mono-kicker">"UNICODE U+A930..U+A942 · needs_review"</span>
                    <h3>{move || get_copy(lang.get()).lab_title}</h3>
                </div>
                <button
                    type="button"
                    class="mode-chip"
                    on:click=move |_| set_selected.set(Vec::new())
                >
                    {move || get_copy(lang.get()).lab_clear}
                </button>
            </div>
            <p class="panel-sub">{move || get_copy(lang.get()).lab_desc}</p>

            <div class="preset-row">
                <button type="button" class="preset-pill" on:click=move |_| set_selected.set(vec![6, 4, 0])>
                    "Ta-Ba-Ka"
                </button>
                <button type="button" class="preset-pill" on:click=move |_| set_selected.set(vec![14, 5, 3, 2])>
                    "La-Ma-Pa-Nga"
                </button>
                <button type="button" class="preset-pill" on:click=move |_| set_selected.set(vec![16, 0, 12])>
                    "Sa-Ka-Ya"
                </button>
            </div>

            <div class="glyph-pad">
                {AKSARA_LAMPUNG
                    .iter()
                    .enumerate()
                    .map(|(idx, item)| {
                        view! {
                            <button
                                type="button"
                                class="glyph-btn"
                                on:click=move |_| {
                                    set_selected.update(|list| {
                                        if list.len() >= 9 {
                                            list.remove(0);
                                        }
                                        list.push(idx);
                                    });
                                }
                            >
                                <span class="g-char">{item.glyph}</span>
                                <span class="g-lat">{item.latin}</span>
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            <div class="byte-readout">
                <div class="readout-glyphs">
                    {move || {
                        let s = combined_glyphs();
                        if s.is_empty() { "—".to_string() } else { s }
                    }}
                </div>
                <div class="readout-codepoints">
                    {move || {
                        let s = combined_latin();
                        if s.is_empty() { "Pilih aksara di atas".to_string() } else { s }
                    }}
                </div>
                <code class="readout-hex">
                    {move || {
                        let h = combined_hex();
                        if h.is_empty() { "UTF-8 HEX: --".to_string() } else { format!("UTF-8 HEX: {h}") }
                    }}
                </code>
            </div>
        </div>
    }
}

/// Verified Dicoding Credentials Grid with Smooth Transition Modal + Escape Key Support.
#[component]
pub fn CredentialsGridWithModal(lang: ReadSignal<Lang>) -> impl IntoView {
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

    view! {
        <div>
            <div class="credentials-grid">
                {CERTIFICATIONS
                    .iter()
                    .enumerate()
                    .map(|(idx, cert)| {
                        view! {
                            <article
                                class="credential-card reveal-on-scroll"
                                style=format!("--stagger: {}ms;", idx * 55)
                            >
                                <div class="cred-top">
                                    <span class="cred-id">{cert.code}</span>
                                    <span class="cred-year">{cert.year}</span>
                                </div>
                                <h3>{cert.title}</h3>
                                <p class="cred-issuer">"Dicoding Indonesia"</p>
                                <div class="cred-bottom">
                                    <span class="cred-track">{cert.track}</span>
                                    <button
                                        type="button"
                                        class="cred-open-btn"
                                        on:click=move |_| set_active_cert.set(Some(cert))
                                    >
                                        {move || get_copy(lang.get()).cert_inspect}
                                    </button>
                                </div>
                            </article>
                        }
                    })
                    .collect_view()}
            </div>

            <div
                class="cert-modal-backdrop"
                class:is-open={move || active_cert.get().is_some()}
                role="dialog"
                aria-modal="true"
                aria-hidden={move || active_cert.get().is_none().to_string()}
                on:click=move |_| set_active_cert.set(None)
            >
                <div
                    class="cert-modal-box"
                    on:click=move |ev| ev.stop_propagation()
                >
                    <div class="cred-top">
                        <span class="cred-id">{move || active_cert.get().map(|c| c.code).unwrap_or("")}</span>
                        <span class="cred-year">{move || active_cert.get().map(|c| c.year).unwrap_or("")}</span>
                    </div>
                    <h3>{move || active_cert.get().map(|c| c.title).unwrap_or("")}</h3>
                    <p class="cred-issuer">"Dicoding Indonesia · Verified Curriculum"</p>
                    <p class="cert-modal-scope">{move || active_cert.get().map(|c| c.scope).unwrap_or("")}</p>
                    <button
                        type="button"
                        class="neo-cta cta-emerald"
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

/// Serverless AI Assistant (/api/chat) & Lampung Pantun (/api/pantun) with Live Char Counters.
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
        <div class="two-col-panels">
            <div class="neo-panel reveal-on-scroll">
                <div class="panel-head-row">
                    <h3>{move || get_copy(lang.get()).chat_title}</h3>
                    <span class="period-pill">{move || format!("POST /api/chat · {}", lang.get().label())}</span>
                </div>
                <p class="panel-sub">{move || get_copy(lang.get()).chat_notice}</p>

                <div class="chat-window" role="log" aria-live="polite">
                    <Show
                        when=move || !messages.get().is_empty()
                        fallback=move || {
                            view! {
                                <div class="chat-starter">
                                    <p>{move || get_copy(lang.get()).chat_empty}</p>
                                    <div class="starter-chips">
                                        <button
                                            type="button"
                                            class="preset-pill"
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
                                            class="preset-pill"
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
                                    <div class=if is_user { "msg-bubble is-user" } else { "msg-bubble is-bot" }>
                                        <p>{turn.content}</p>
                                    </div>
                                }
                            }
                        />
                    </Show>
                    <Show when=move || chat_loading.get()>
                        <p class="thinking-line">{move || get_copy(lang.get()).chat_thinking}</p>
                    </Show>
                </div>

                {move || {
                    chat_error.get().map(|err| {
                        view! { <p class="alert-error" role="alert">{err}</p> }
                    })
                }}

                <form class="inline-api-form" on:submit=on_chat_submit>
                    <div class="input-with-count">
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
                        <span class="char-counter">{move || format!("{}/500", chat_input.get().chars().count())}</span>
                    </div>
                    <button
                        type="submit"
                        class="send-emerald-btn"
                        disabled=move || chat_loading.get() || chat_input.get().trim().is_empty()
                    >
                        <span>{move || get_copy(lang.get()).chat_send}</span>
                        {social_icon("send")}
                    </button>
                </form>
            </div>

            <div class="neo-panel reveal-on-scroll">
                <div class="panel-head-row">
                    <h3>{move || get_copy(lang.get()).pantun_title}</h3>
                    <span class="review-pill">"needs_review"</span>
                </div>
                <p class="panel-sub">{move || get_copy(lang.get()).pantun_subtitle}</p>

                <div class="preset-row">
                    {["Kopi Lampung", "Python AI", "Way Kambas"]
                        .into_iter()
                        .map(|preset| {
                            view! {
                                <button
                                    type="button"
                                    class="preset-pill"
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

                <form class="inline-api-form" on:submit=on_pantun_submit>
                    <div class="input-with-count">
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
                        <span class="char-counter">{move || format!("{}/60", topic.get().chars().count())}</span>
                    </div>
                    <button
                        type="submit"
                        class="send-gold-btn"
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
                        view! { <p class="alert-error" role="alert">{err}</p> }
                    })
                }}

                {move || {
                    pantun_result.get().map(|res| {
                        view! {
                            <blockquote class="pantun-verse-box">
                                {res
                                    .pantun
                                    .into_iter()
                                    .map(|line| view! { <p class="verse-line">{line}</p> })
                                    .collect_view()}
                                {res.needs_review.then(|| {
                                    view! {
                                        <footer class="verse-review-foot">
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

/// Zaki-Style Contact Form with Live 0/1000 Counter, Emerald Paper-Plane Button, & Guestbook.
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
                    <p class="config-banner">
                        {move || get_copy(lang.get()).supabase_unconfigured}
                    </p>
                }
            })}

            <div class="two-col-panels">
                <form class="neo-panel contact-form-card reveal-on-scroll" on:submit=on_contact>
                    <h3>{move || get_copy(lang.get()).contact_title}</h3>

                    <div class="field-group">
                        <label for="ct-name">{move || get_copy(lang.get()).guestbook_name} <span class="req">"*"</span></label>
                        <input
                            id="ct-name"
                            type="text"
                            maxlength="100"
                            required
                            placeholder="Waldi / Recruiter"
                            prop:value=move || ct_name.get()
                            on:input=move |ev| set_ct_name.set(event_target_value(&ev))
                            disabled=!configured
                        />
                    </div>

                    <div class="field-group">
                        <label for="ct-email">{move || get_copy(lang.get()).contact_email} <span class="req">"*"</span></label>
                        <input
                            id="ct-email"
                            type="email"
                            maxlength="254"
                            required
                            placeholder="name@company.com"
                            prop:value=move || ct_email.get()
                            on:input=move |ev| set_ct_email.set(event_target_value(&ev))
                            disabled=!configured
                        />
                    </div>

                    <div class="field-group">
                        <div class="label-count-row">
                            <label for="ct-msg">{move || get_copy(lang.get()).contact_message} <span class="req">"*"</span></label>
                            <span class="char-counter">{move || format!("{}/1000", ct_msg.get().chars().count())}</span>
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

                    <button type="submit" class="full-emerald-submit" disabled=move || !configured || ct_busy.get()>
                        <span>{move || get_copy(lang.get()).contact_submit}</span>
                        {social_icon("send")}
                    </button>

                    {move || match ct_status.get() {
                        Some(Ok(msg)) => Some(view! { <p class="alert-ok">{msg}</p> }.into_any()),
                        Some(Err(err)) => Some(view! { <p class="alert-error" role="alert">{err}</p> }.into_any()),
                        None => None,
                    }}
                </form>

                <div class="contact-side-stack">
                    <form class="neo-panel contact-form-card reveal-on-scroll" on:submit=on_guestbook>
                        <h3>{move || get_copy(lang.get()).guestbook_title}</h3>

                        <div class="field-group">
                            <label for="gb-name">{move || get_copy(lang.get()).guestbook_name} <span class="req">"*"</span></label>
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

                        <div class="field-group">
                            <div class="label-count-row">
                                <label for="gb-msg">{move || get_copy(lang.get()).guestbook_message} <span class="req">"*"</span></label>
                                <span class="char-counter">{move || format!("{}/500", gb_msg.get().chars().count())}</span>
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

                        <button type="submit" class="send-gold-btn full-w" disabled=move || !configured || gb_busy.get()>
                            {move || get_copy(lang.get()).guestbook_submit}
                        </button>

                        {move || match gb_status.get() {
                            Some(Ok(msg)) => Some(view! { <p class="alert-ok">{msg}</p> }.into_any()),
                            Some(Err(err)) => Some(view! { <p class="alert-error" role="alert">{err}</p> }.into_any()),
                            None => None,
                        }}
                    </form>

                    // Zaki-style crisp vertical social directory with rounded-square SVG tiles
                    <div class="neo-panel social-directory reveal-on-scroll">
                        <a href="https://github.com/WaldiBahyHanif" target="_blank" rel="noopener noreferrer" class="social-dir-row">
                            <span class="social-sq-icon">{social_icon("github")}</span>
                            <div>
                                <strong>"WaldiBahyHanif"</strong>
                                <span>"GitHub Repositories"</span>
                            </div>
                        </a>
                        <a href="https://www.linkedin.com/in/waldi-bahy" target="_blank" rel="noopener noreferrer" class="social-dir-row">
                            <span class="social-sq-icon">{social_icon("linkedin")}</span>
                            <div>
                                <strong>"Waldi Bahy Hanif Ramadhani"</strong>
                                <span>"LinkedIn Profile"</span>
                            </div>
                        </a>
                        <a href="mailto:waldibahyhaniframadhani@gmail.com" class="social-dir-row">
                            <span class="social-sq-icon">{social_icon("mail")}</span>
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
