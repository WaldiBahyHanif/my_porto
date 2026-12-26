use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use crate::api::{
    has_supabase_config, post_chat, post_pantun, public_asset_url, submit_contact,
    submit_guestbook, ApiError, ChatTurn, PantunResponse,
};
use crate::data::{Project, Skill};
use crate::i18n::{get_copy, Lang, AKSARA_LAMPUNG};

/// Fast Multilingual Greeting Preloader Curtain.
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
                gloo_timers::future::TimeoutFuture::new(280).await;
                if done.get_untracked() {
                    return;
                }
                set_step.set(i);
            }
            gloo_timers::future::TimeoutFuture::new(320).await;
            set_done.set(true);
        });
    });

    view! {
        <div
            class="preloader-curtain"
            class:is-hidden=move || done.get()
            aria-hidden=move || done.get().to_string()
        >
            <span class="preloader-word">{move || words[step.get()]}</span>
            <button
                type="button"
                class="preloader-skip"
                on:click=move |_| set_done.set(true)
            >
                "Skip"
            </button>
        </div>
    }
}

/// Rotating Role Ticker (zaki-ramadhan style).
#[component]
pub fn RotatingRoleTicker(reduced_motion: ReadSignal<bool>) -> impl IntoView {
    let roles = [
        "Back-End & Applied AI Engineer",
        "Generative AI Cohort · Asah 2026 (Dicoding × GoTo)",
        "Informatics Undergraduate · UTY",
        "Network Systems & Rust/WASM Builder",
    ];
    let (idx, set_idx) = signal(0_usize);

    Effect::new(move |_| {
        if reduced_motion.get() {
            return;
        }
        spawn_local(async move {
            loop {
                gloo_timers::future::TimeoutFuture::new(2600).await;
                set_idx.update(|i| *i = (*i + 1) % roles.len());
            }
        });
    });

    view! {
        <div class="role-ticker">
            <span class="live-dot" aria-hidden="true"></span>
            <span class="ticker-text">{move || roles[idx.get()]}</span>
        </div>
    }
}

/// Interactive 3D-tilting Studio Portrait Card inside Zaki-style Split Bento Hero.
#[component]
pub fn HeroPortraitCard(reduced_motion: ReadSignal<bool>) -> impl IntoView {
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
                    set_ry.set((nx * 8.0).clamp(-8.0, 8.0));
                    set_rx.set((-ny * 8.0).clamp(-8.0, 8.0));
                }
            }
        }
    };

    let on_leave = move |_| {
        set_rx.set(0.0);
        set_ry.set(0.0);
    };

    let style = move || {
        if reduced_motion.get() {
            "transform: none;".to_string()
        } else {
            format!(
                "transform: perspective(1000px) rotateX({:.2}deg) rotateY({:.2}deg);",
                rx.get(),
                ry.get()
            )
        }
    };

    view! {
        <div
            class="bento-card portrait-card"
            style=style
            on:mousemove=on_move
            on:mouseleave=on_leave
        >
            <div class="portrait-img-wrap">
                <img
                    src="/images/waldi.jpg"
                    alt="Waldi Bahy Hanif Ramadhani"
                    class="portrait-img"
                    decoding="async"
                />
            </div>
            <div class="portrait-footer">
                <div>
                    <strong>"Waldi Bahy Hanif Ramadhani"</strong>
                    <span>"Sleman, Yogyakarta · Lampung Heritage"</span>
                </div>
                <span class="tapis-mini-bar" aria-hidden="true"></span>
            </div>
        </div>
    }
}

/// Interactive "Way" Educational & Engineering Journey Tracker (inspired by enjuen's Flight Tracker!).
#[component]
pub fn WayJourneyTracker(lang: ReadSignal<Lang>) -> impl IntoView {
    #[derive(Clone, Copy)]
    struct Stop {
        code: &'static str,
        year: &'static str,
        title: &'static str,
        place: &'static str,
        detail: &'static str,
        cx: f64,
        cy: f64,
    }

    let stops = [
        Stop {
            code: "LPG",
            year: "Origins",
            title: "Lampung Cultural Roots",
            place: "Sang Bumi Ruwa Jurai",
            detail: "Membawa filosofi keterbukaan (Nemui Nyimah) dan gotong royong (Sakai Sambayan) serta ketertarikan pada rekayasa sistem dan teknologi.",
            cx: 80.0,
            cy: 120.0,
        },
        Stop {
            code: "UTY",
            year: "Sep 2024",
            title: "S1 Informatika — Universitas Teknologi Yogyakarta",
            place: "Sleman, DI Yogyakarta",
            detail: "Mendalami arsitektur perangkat lunak, struktur data, basis data relasional (SQL), pemrograman Java & PHP, serta konfigurasi & routing jaringan.",
            cx: 290.0,
            cy: 64.0,
        },
        Stop {
            code: "ASAH",
            year: "Agu 2026",
            title: "Generative AI Engineer Cohort — Asah 2026 (Dicoding × GoTo)",
            place: "Intensive Industry Program",
            detail: "Membangun sistem rekomendasi menu AI end-to-end, chatbot percakapan, arsitektur REST API model-serving UMKM, serta pipeline ML Python, Scikit-learn, dan TensorFlow.",
            cx: 520.0,
            cy: 112.0,
        },
        Stop {
            code: "EDGE",
            year: "2026+",
            title: "Full-Stack AI & WebAssembly Production",
            place: "Cloud · Serverless · Open to Collaborate",
            detail: "Menggabungkan Rust/Leptos WASM, Supabase RLS, AWS Cloud & Gen AI untuk membangun produk web yang cepat, aman, dan berdampak nyata.",
            cx: 720.0,
            cy: 56.0,
        },
    ];

    let (active, set_active) = signal(2_usize);

    view! {
        <div class="bento-card journey-card reveal-on-scroll">
            <div class="journey-head">
                <div>
                    <span class="section-eyebrow">"INTERACTIVE ROUTE · WAY JOURNEY"</span>
                    <h3>{move || get_copy(lang.get()).experience_label}</h3>
                </div>
                <div class="journey-nav">
                    {(0..4)
                        .map(|i| {
                            let code = stops[i].code;
                            view! {
                                <button
                                    type="button"
                                    class="journey-tab"
                                    class:is-active=move || active.get() == i
                                    on:click=move |_| set_active.set(i)
                                >
                                    {code}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
            </div>

            <div class="journey-map-wrap">
                <svg class="journey-svg" viewBox="0 0 800 170" role="img" aria-label="Peta perjalanan pendidikan dan rekayasa Waldi">
                    <path
                        d="M80 120 Q185 35 290 64 T520 112 T720 56"
                        fill="none"
                        stroke="rgba(255,255,255,0.16)"
                        stroke-width="2.5"
                        stroke-dasharray="6 6"
                    />
                    <path
                        d="M80 120 Q185 35 290 64 T520 112 T720 56"
                        fill="none"
                        stroke="#F5C451"
                        stroke-width="2.5"
                        class="journey-path-active"
                    />
                    {(0..4)
                        .map(|i| {
                            let s = &stops[i];
                            let cx = s.cx;
                            let cy = s.cy;
                            let code = s.code;
                            view! {
                                <g
                                    class="journey-pin"
                                    on:click=move |_| set_active.set(i)
                                >
                                    <circle
                                        cx=cx
                                        cy=cy
                                        r=move || if active.get() == i { "11" } else { "6" }
                                        fill=move || if active.get() == i { "#10B981" } else { "#F5C451" }
                                        opacity=move || if active.get() == i { "0.28" } else { "0.2" }
                                    />
                                    <circle
                                        cx=cx
                                        cy=cy
                                        r="5"
                                        fill=move || if active.get() == i { "#10B981" } else { "#F5C451" }
                                    />
                                    <text x=cx y=cy + 24.0 text-anchor="middle" fill="#cbd5e1" font-size="11" font-family="JetBrains Mono, monospace">
                                        {code}
                                    </text>
                                </g>
                            }
                        })
                        .collect_view()}
                </svg>
            </div>

            <div class="journey-detail">
                <div class="journey-meta-row">
                    <span class="emerald-badge">{move || stops[active.get()].year}</span>
                    <span class="muted-place">{move || stops[active.get()].place}</span>
                </div>
                <h4>{move || stops[active.get()].title}</h4>
                <p>{move || stops[active.get()].detail}</p>
            </div>
        </div>
    }
}

/// Filterable Tech Stack Bento with Skill Categories & Counts (zaki-ramadhan signature!).
#[component]
pub fn FilterableStackBento(
    #[allow(unused_variables)] lang: ReadSignal<Lang>,
    skills: ReadSignal<Vec<Skill>>,
) -> impl IntoView {
    let (filter, set_filter) = signal("All");

    let categorize = |name: &str| -> (&'static str, &'static str) {
        let lower = name.to_lowercase();
        if lower.contains("python")
            || lower.contains("tensor")
            || lower.contains("deep")
            || lower.contains("vision")
            || lower.contains("scikit")
            || lower.contains("ai")
        {
            ("AI & ML", "2 Projects")
        } else if lower.contains("java")
            || lower.contains("php")
            || lower.contains("api")
            || lower.contains("sql")
            || lower.contains("supabase")
        {
            ("Backend & DB", "Core Stack")
        } else {
            ("Systems & Cloud", "Production")
        }
    };

    let filtered_skills = move || {
        let f = filter.get();
        skills
            .get()
            .into_iter()
            .filter(|s| {
                if f == "All" {
                    return true;
                }
                let (cat, _) = categorize(&s.name);
                cat == f
            })
            .collect::<Vec<_>>()
    };

    view! {
        <div class="stack-section-wrap reveal-on-scroll">
            <div class="filter-tabs" role="tablist">
                {["All", "AI & ML", "Backend & DB", "Systems & Cloud"]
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

            <div class="stack-bento-grid">
                <For
                    each=filtered_skills
                    key=|s| s.name.clone()
                    children=move |skill| {
                        let (cat, badge) = categorize(&skill.name);
                        view! {
                            <div class="skill-bento-item">
                                <div class="skill-item-top">
                                    <strong>{skill.name}</strong>
                                    <span class="skill-cat-tag">{cat}</span>
                                </div>
                                <span class="skill-count-sub">{badge}</span>
                            </div>
                        }
                    }
                />
            </div>
        </div>
    }
}

/// Real-Time 3D Wireframe Icosahedron & Orbital Rings Canvas (60fps Rust/WASM).
#[component]
pub fn Real3DGeometryCanvas(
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
        let Some(canvas_el) = canvas_ref.get() else {
            return;
        };
        let canvas: web_sys::HtmlCanvasElement = canvas_el;
        let Some(win) = web_sys::window() else {
            return;
        };
        canvas.set_width(420);
        canvas.set_height(420);

        let Ok(Some(ctx_obj)) = canvas.get_context("2d") else {
            return;
        };
        let Ok(ctx) = ctx_obj.dyn_into::<web_sys::CanvasRenderingContext2d>() else {
            return;
        };

        let phi = (1.0 + 5.0_f64.sqrt()) / 2.0;
        let raw_verts: [(f64, f64, f64); 12] = [
            (-1.0, phi, 0.0), (1.0, phi, 0.0), (-1.0, -phi, 0.0), (1.0, -phi, 0.0),
            (0.0, -1.0, phi), (0.0, 1.0, phi), (0.0, -1.0, -phi), (0.0, 1.0, -phi),
            (phi, 0.0, -1.0), (phi, 0.0, 1.0), (-phi, 0.0, -1.0), (-phi, 0.0, 1.0),
        ];
        let verts: Vec<(f64, f64, f64)> = raw_verts
            .iter()
            .map(|(x, y, z)| {
                let len = (x * x + y * y + z * z).sqrt();
                (x / len, y / len, z / len)
            })
            .collect();

        let edges: [(usize, usize); 30] = [
            (0, 11), (0, 5), (0, 1), (0, 7), (0, 10),
            (1, 5), (5, 11), (11, 10), (10, 7), (7, 1),
            (3, 9), (3, 4), (3, 2), (3, 6), (3, 8),
            (4, 9), (2, 4), (6, 2), (8, 6), (9, 8),
            (4, 5), (2, 11), (6, 10), (8, 7), (9, 1),
            (5, 9), (11, 4), (10, 2), (7, 6), (1, 8),
        ];

        let ring_pts: Vec<(f64, f64, f64)> = (0..28)
            .map(|i| {
                let a = (i as f64 / 28.0) * std::f64::consts::TAU;
                (a.cos() * 1.44, a.sin() * 1.44, 0.0)
            })
            .collect();

        let mut angle = 0.0_f64;
        let raf_cb: std::rc::Rc<std::cell::RefCell<Option<wasm_bindgen::closure::Closure<dyn FnMut()>>>> =
            std::rc::Rc::new(std::cell::RefCell::new(None));
        let raf_cb_clone = raf_cb.clone();
        let win_clone = win.clone();

        *raf_cb.borrow_mut() = Some(wasm_bindgen::closure::Closure::new(move || {
            if reduced_motion.get_untracked() {
                return;
            }
            angle += 0.01;
            let cw = canvas.width() as f64;
            let ch = canvas.height() as f64;
            let cx = cw * 0.5;
            let cy = ch * 0.5;
            ctx.clear_rect(0.0, 0.0, cw, ch);

            let sp = scroll_progress.get_untracked();
            let px = (pointer_x.get_untracked() / 1200.0 - 0.5).clamp(-0.6, 0.6);
            let py = (pointer_y.get_untracked() / 800.0 - 0.5).clamp(-0.6, 0.6);

            let ax = angle * 0.7 + py * 1.1 + sp * 3.0;
            let ay = angle + px * 1.4 + sp * 4.2;

            let rotate_project = |(x, y, z): (f64, f64, f64), r: f64| -> (f64, f64, f64) {
                let y1 = y * ax.cos() - z * ax.sin();
                let z1 = y * ax.sin() + z * ax.cos();
                let x2 = x * ay.cos() + z1 * ay.sin();
                let z2 = -x * ay.sin() + z1 * ay.cos();
                let fov = 3.8;
                let scale = fov / (fov + z2 + 1.8);
                (cx + x2 * r * scale, cy + y1 * r * scale, z2)
            };

            let radius = 148.0;
            let projected: Vec<(f64, f64, f64)> = verts
                .iter()
                .map(|&v| rotate_project(v, radius))
                .collect();

            ctx.set_line_width(1.3);
            for &(a, b) in edges.iter() {
                let (x1, y1, z1) = projected[a];
                let (x2, y2, z2) = projected[b];
                let depth = ((z1 + z2) * 0.5 + 1.2) / 2.4;
                let alpha = (0.16 + (1.0 - depth).clamp(0.0, 1.0) * 0.72).clamp(0.15, 0.88);
                ctx.set_stroke_style_str(&format!("rgba(245, 196, 81, {alpha:.2})"));
                ctx.begin_path();
                ctx.move_to(x1, y1);
                ctx.line_to(x2, y2);
                ctx.stroke();
            }

            for (i, &(x, y, z)) in projected.iter().enumerate() {
                let r = (2.4 + (1.0 - z).max(0.0) * 1.9).clamp(2.0, 4.8);
                ctx.set_fill_style_str(if i % 3 == 0 { "#E63946" } else { "#10B981" });
                ctx.begin_path();
                let _ = ctx.arc(x, y, r, 0.0, std::f64::consts::TAU);
                ctx.fill();
            }

            ctx.set_line_width(1.1);
            ctx.set_stroke_style_str("rgba(16, 185, 129, 0.5)");
            ctx.begin_path();
            for (idx, &p) in ring_pts.iter().enumerate() {
                let ty = p.1 * 0.55 - p.2 * 0.83;
                let tz = p.1 * 0.83 + p.2 * 0.55;
                let (rx, ry, _) = rotate_project((p.0, ty, tz), radius * 0.96);
                if idx == 0 { ctx.move_to(rx, ry); } else { ctx.line_to(rx, ry); }
            }
            ctx.close_path();
            ctx.stroke();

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
            <canvas node_ref=canvas_ref class="wasm-3d-canvas" aria-hidden="true"></canvas>
        </Show>
    }
}

/// Interactive Aksara Lampung ↔ UTF-8 Byte Lab.
#[component]
pub fn AksaraByteLab(lang: ReadSignal<Lang>) -> impl IntoView {
    let (selected, set_selected) = signal::<Vec<usize>>(vec![0, 1, 2]);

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
                    <span class="section-eyebrow">"LAMPUNG × UTF-8 · needs_review"</span>
                    <h3>{move || get_copy(lang.get()).lab_title}</h3>
                    <p class="card-sub">{move || get_copy(lang.get()).lab_desc}</p>
                </div>
                <button
                    type="button"
                    class="btn-ghost-sm"
                    on:click=move |_| set_selected.set(Vec::new())
                >
                    {move || get_copy(lang.get()).lab_clear}
                </button>
            </div>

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
                <div class="screen-aksara">
                    {move || {
                        let s = combined_glyphs();
                        if s.is_empty() { "—".to_string() } else { s }
                    }}
                </div>
                <div class="screen-latin">
                    {move || {
                        let s = combined_latin();
                        if s.is_empty() { "Klik aksara di atas".to_string() } else { s }
                    }}
                </div>
                <code class="screen-hex">
                    {move || {
                        let h = combined_hex();
                        if h.is_empty() { "UTF-8: 00 00 00".to_string() } else { format!("UTF-8: {h}") }
                    }}
                </code>
            </div>
        </div>
    }
}

/// Matte Bento Project Card (zaki-ramadhan style).
#[component]
pub fn ProjectBentoCard(
    index: usize,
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

    view! {
        <article class="bento-card project-card reveal-on-scroll">
            <div class="project-top-meta">
                <span class="project-num">{format!("{:02}", index + 1)}</span>
                <div class="project-right-meta">
                    <span class="year-pill">{year_label}</span>
                    {project.needs_review.then(|| {
                        view! {
                            <span class="review-pill">
                                {move || get_copy(lang.get()).project_needs_review}
                            </span>
                        }
                    })}
                </div>
            </div>

            <h3 class="project-title">{project.title}</h3>

            <Show when=move || opened.get()>
                <div>
                    {img_url.clone().map(|src| {
                        view! {
                            <div class="project-media">
                                <img src=src alt=title_alt.clone() loading="lazy" decoding="async" />
                            </div>
                        }
                    })}
                    <p class="project-summary">{project.summary.clone()}</p>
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
                class="btn-ghost-sm mt-toggle"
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

/// AI Assistant & Pantun Cards inside Matte Bento.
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
        <div class="two-col-grid">
            <div class="bento-card reveal-on-scroll">
                <div class="card-head">
                    <h3>{move || get_copy(lang.get()).chat_title}</h3>
                    <span class="emerald-badge">{move || lang.get().code().to_uppercase()}</span>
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
                        class="btn-emerald"
                        disabled=move || chat_loading.get() || chat_input.get().trim().is_empty()
                    >
                        {move || get_copy(lang.get()).chat_send}
                    </button>
                </form>
            </div>

            <div class="bento-card reveal-on-scroll">
                <div class="card-head">
                    <h3>{move || get_copy(lang.get()).pantun_title}</h3>
                    <span class="review-pill">"needs_review"</span>
                </div>
                <p class="card-sub">{move || get_copy(lang.get()).pantun_subtitle}</p>

                <div class="chip-row">
                    {["Kopi Lampung", "Python AI", "Krakatau"]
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
                        class="btn-gold"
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

/// Guestbook & Direct Contact inside Matte Bento.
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
            <div class="two-col-grid">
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
                    <button type="submit" class="btn-gold" disabled=move || !configured || gb_busy.get()>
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
                    <button type="submit" class="btn-emerald" disabled=move || !configured || ct_busy.get()>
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
