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

/// REAL 3D Wireframe Icosahedron + Dual Tilted Orbital Rings rendered in 60fps Rust/WASM!
/// Unobstructed centerpiece inside the Sticky Scroll-Scrubbed Hero.
#[component]
pub fn Real3DGeometryCanvas(
    reduced_motion: ReadSignal<bool>,
    pointer_x: ReadSignal<f64>,
    pointer_y: ReadSignal<f64>,
    hero_scroll: ReadSignal<f64>,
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
        canvas.set_width(640);
        canvas.set_height(640);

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

        let ring_pts: Vec<(f64, f64, f64)> = (0..32)
            .map(|i| {
                let a = (i as f64 / 32.0) * std::f64::consts::TAU;
                (a.cos() * 1.46, a.sin() * 1.46, 0.0)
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
            angle += 0.009;
            let cw = canvas.width() as f64;
            let ch = canvas.height() as f64;
            let cx = cw * 0.5;
            let cy = ch * 0.5;
            ctx.clear_rect(0.0, 0.0, cw, ch);

            let hs = hero_scroll.get_untracked();
            let px = (pointer_x.get_untracked() / 1200.0 - 0.5).clamp(-0.6, 0.6);
            let py = (pointer_y.get_untracked() / 800.0 - 0.5).clamp(-0.6, 0.6);

            let ax = angle * 0.65 + py * 1.2 + hs * 2.4;
            let ay = angle + px * 1.5 + hs * 3.4;
            let az = angle * 0.3;

            let rotate_project = |(x, y, z): (f64, f64, f64), r: f64| -> (f64, f64, f64) {
                let y1 = y * ax.cos() - z * ax.sin();
                let z1 = y * ax.sin() + z * ax.cos();
                let x2 = x * ay.cos() + z1 * ay.sin();
                let z2 = -x * ay.sin() + z1 * ay.cos();
                let x3 = x2 * az.cos() - y1 * az.sin();
                let y3 = x2 * az.sin() + y1 * az.cos();
                let fov = 3.8;
                let scale = fov / (fov + z2 + 1.8);
                (cx + x3 * r * scale, cy + y3 * r * scale, z2)
            };

            let radius = 195.0 + hs * 65.0;
            let projected: Vec<(f64, f64, f64)> = verts
                .iter()
                .map(|&v| rotate_project(v, radius))
                .collect();

            // Gold icosahedron edges
            ctx.set_line_width(1.4);
            for &(a, b) in edges.iter() {
                let (x1, y1, z1) = projected[a];
                let (x2, y2, z2) = projected[b];
                let depth = ((z1 + z2) * 0.5 + 1.2) / 2.4;
                let alpha = (0.16 + (1.0 - depth).clamp(0.0, 1.0) * 0.72).clamp(0.14, 0.88);
                ctx.set_stroke_style_str(&format!("rgba(245, 196, 81, {alpha:.2})"));
                ctx.begin_path();
                ctx.move_to(x1, y1);
                ctx.line_to(x2, y2);
                ctx.stroke();
            }

            // Glowing cyan & crimson vertices
            for (i, &(x, y, z)) in projected.iter().enumerate() {
                let r = (2.6 + (1.0 - z).max(0.0) * 2.2).clamp(2.2, 5.8);
                ctx.set_fill_style_str(if i % 3 == 0 { "#E63946" } else { "#22D3EE" });
                ctx.begin_path();
                let _ = ctx.arc(x, y, r, 0.0, std::f64::consts::TAU);
                ctx.fill();
            }

            // Orbital ring 1 (Cyan)
            ctx.set_line_width(1.3);
            ctx.set_stroke_style_str("rgba(34, 211, 238, 0.52)");
            ctx.begin_path();
            for (idx, &p) in ring_pts.iter().enumerate() {
                let ty = p.1 * 0.55 - p.2 * 0.83;
                let tz = p.1 * 0.83 + p.2 * 0.55;
                let (rx, ry, _) = rotate_project((p.0, ty, tz), radius * 0.98);
                if idx == 0 { ctx.move_to(rx, ry); } else { ctx.line_to(rx, ry); }
            }
            ctx.close_path();
            ctx.stroke();

            // Orbital ring 2 (Crimson)
            ctx.set_stroke_style_str("rgba(230, 57, 70, 0.45)");
            ctx.begin_path();
            for (idx, &p) in ring_pts.iter().enumerate() {
                let tx = p.0 * 0.6 - p.2 * 0.8;
                let tz = p.0 * 0.8 + p.2 * 0.6;
                let (rx, ry, _) = rotate_project((tx, p.1, tz), radius * 0.86);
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
            <canvas node_ref=canvas_ref class="hero-3d-canvas" aria-hidden="true"></canvas>
        </Show>
    }
}

/// Sticky Scroll-Scrubbed 3D Cinematic Hero (inspired by ekawahyu + styfensagala).
/// As you scroll through this 165vh stage, the monumental name parts left/right,
/// the 3D icosahedron spins & zooms, and the Krakatau ridge rises!
#[component]
pub fn StickyScrollHero(
    lang: ReadSignal<Lang>,
    hero_scroll: ReadSignal<f64>,
    pointer_x: ReadSignal<f64>,
    pointer_y: ReadSignal<f64>,
    reduced_motion: ReadSignal<bool>,
) -> impl IntoView {
    let line1_style = move || {
        if reduced_motion.get() {
            "transform: none;".to_string()
        } else {
            let p = hero_scroll.get();
            format!("transform: translate3d({:.1}px, 0, 0);", -p * 170.0)
        }
    };

    let line2_style = move || {
        if reduced_motion.get() {
            "transform: none;".to_string()
        } else {
            let p = hero_scroll.get();
            format!("transform: translate3d({:.1}px, 0, 0);", p * 170.0)
        }
    };

    let ridge_style = move || {
        if reduced_motion.get() {
            "transform: none;".to_string()
        } else {
            let p = hero_scroll.get();
            format!("transform: translate3d(0, {:.1}px, 0);", (1.0 - p) * 55.0)
        }
    };

    let sub_style = move || {
        if reduced_motion.get() {
            "opacity: 1;".to_string()
        } else {
            let p = hero_scroll.get();
            let op = (1.0 - p * 1.15).clamp(0.15, 1.0);
            format!("opacity: {op:.2}; transform: translate3d(0, {:.1}px, 0);", p * -24.0)
        }
    };

    view! {
        <section id="top" class="hero-scroll-stage">
            <div class="hero-sticky-viewport">
                <div class="hero-aurora" aria-hidden="true"></div>

                // Unobstructed Real-Time 3D Sculpture right in the center!
                <Real3DGeometryCanvas
                    reduced_motion=reduced_motion
                    pointer_x=pointer_x
                    pointer_y=pointer_y
                    hero_scroll=hero_scroll
                />

                // Layered Krakatau & Way Horizon rising on scroll
                <svg
                    class="hero-krakatau"
                    style=ridge_style
                    viewBox="0 0 1440 260"
                    preserveAspectRatio="none"
                    aria-hidden="true"
                >
                    <defs>
                        <linearGradient id="ridgeFill" x1="0%" y1="0%" x2="0%" y2="100%">
                            <stop offset="0%" stop-color="#172038" stop-opacity="0.92" />
                            <stop offset="100%" stop-color="#090C14" stop-opacity="1" />
                        </linearGradient>
                        <linearGradient id="wayGlow" x1="0%" y1="0%" x2="100%" y2="0%">
                            <stop offset="0%" stop-color="#22D3EE" stop-opacity="0" />
                            <stop offset="35%" stop-color="#22D3EE" stop-opacity="0.7" />
                            <stop offset="55%" stop-color="#F5C451" stop-opacity="0.9" />
                            <stop offset="80%" stop-color="#E63946" stop-opacity="0.65" />
                            <stop offset="100%" stop-color="#E63946" stop-opacity="0" />
                        </linearGradient>
                    </defs>
                    <path
                        d="M0 220 L180 155 L340 190 L520 96 L650 158 L780 58 L920 150 L1080 104 L1240 176 L1360 128 L1440 184 L1440 260 L0 260 Z"
                        fill="url(#ridgeFill)"
                    />
                    <path
                        d="M0 236 Q360 214 720 236 T1440 236"
                        fill="none"
                        stroke="url(#wayGlow)"
                        stroke-width="2"
                    />
                </svg>

                <div class="hero-center-content">
                    <p class="hero-kicker">"BACK-END · GENERATIVE AI · LAMPUNG HERITAGE"</p>
                    <h1 class="hero-monumental">
                        <span class="hero-line-1" style=line1_style>"WALDI BAHY"</span>
                        <span class="hero-line-2" style=line2_style>"HANIF RAMADHANI"</span>
                    </h1>

                    <div class="hero-sub-wrap" style=sub_style>
                        <p class="hero-lead">{move || get_copy(lang.get()).hero_subtitle}</p>
                        <Show when=move || lang.get().needs_cultural_review()>
                            <p class="review-banner-dark">
                                {move || get_copy(lang.get()).cultural_review_badge}
                            </p>
                        </Show>
                        <div class="hero-cta-row">
                            <a href="#projects" class="btn-gold-solid">
                                {move || get_copy(lang.get()).hero_cta_projects}
                            </a>
                            <a href="#assistant" class="btn-outline-light">
                                {move || get_copy(lang.get()).hero_cta_chat}
                            </a>
                        </div>
                    </div>
                </div>

                <div class="scroll-indicator" aria-hidden="true">
                    <span>"SCROLL"</span>
                    <span class="scroll-bar-anim"></span>
                </div>
            </div>
        </section>
    }
}

/// Dual Counter-Scrolling Kinetic Motion Graphics Bands (physically driven by scroll!).
#[component]
pub fn ScrollDrivenMotionBands(
    scroll_progress: ReadSignal<f64>,
    reduced_motion: ReadSignal<bool>,
) -> impl IntoView {
    let top_style = move || {
        if reduced_motion.get() {
            "transform: none;".to_string()
        } else {
            format!("transform: translate3d({:.1}px, 0, 0);", scroll_progress.get() * -360.0)
        }
    };

    let bot_style = move || {
        if reduced_motion.get() {
            "transform: none;".to_string()
        } else {
            format!("transform: translate3d({:.1}px, 0, 0);", -320.0 + scroll_progress.get() * 360.0)
        }
    };

    view! {
        <div class="kinetic-bands" aria-hidden="true">
            <div class="kinetic-row row-obsidian">
                <div class="kinetic-track" style=top_style>
                    "BACK-END ARCHITECTURE — GENERATIVE AI — PYTHON & TENSORFLOW — LAMPUNG HERITAGE ꤰꤱꤲ — BACK-END ARCHITECTURE — GENERATIVE AI — PYTHON & TENSORFLOW — "
                </div>
            </div>
            <div class="kinetic-row row-gold">
                <div class="kinetic-track" style=bot_style>
                    "RUST & WEBASSEMBLY — NETWORK SYSTEMS — SUPABASE RLS — DICODING ASAH 2026 — RUST & WEBASSEMBLY — NETWORK SYSTEMS — SUPABASE RLS — "
                </div>
            </div>
        </div>
    }
}

/// Filterable Tech Stack Card inside the 12-column Bento Grid.
#[component]
pub fn FilterableStackBento(
    lang: ReadSignal<Lang>,
    skills: ReadSignal<Vec<Skill>>,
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
                    "AI & ML" => {
                        lower.contains("ai")
                            || lower.contains("tensor")
                            || lower.contains("deep")
                            || lower.contains("vision")
                            || lower.contains("scikit")
                            || lower.contains("python")
                    }
                    "Backend" => {
                        lower.contains("java")
                            || lower.contains("php")
                            || lower.contains("sql")
                            || lower.contains("supabase")
                            || lower.contains("api")
                    }
                    "Systems" => {
                        lower.contains("rust")
                            || lower.contains("leptos")
                            || lower.contains("wasm")
                            || lower.contains("webassembly")
                            || lower.contains("network")
                            || lower.contains("aws")
                    }
                    _ => true,
                }
            })
            .collect::<Vec<_>>()
    };

    view! {
        <div class="bento-tile span-5 reveal-on-scroll">
            <h3>{move || get_copy(lang.get()).skills_label}</h3>

            <div class="filter-tabs" role="tablist">
                {["All", "AI & ML", "Backend", "Systems"]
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
                        view! { <li class="stack-chip">{skill.name}</li> }
                    }
                />
            </ul>
        </div>
    }
}

/// Interactive Aksara Lampung ↔ UTF-8 Byte Lab inside the 12-column Bento Grid.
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
        <div class="bento-tile span-7 reveal-on-scroll">
            <div class="card-head">
                <div>
                    <h3>{move || get_copy(lang.get()).lab_title}</h3>
                    <p class="card-sub">{move || get_copy(lang.get()).lab_desc}</p>
                </div>
                <button
                    type="button"
                    class="btn-outline-sm"
                    on:click=move |_| set_selected.set(Vec::new())
                >
                    {move || get_copy(lang.get()).lab_clear}
                </button>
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
                    <div class="screen-aksara">
                        {move || {
                            let s = combined_glyphs();
                            if s.is_empty() { "—".to_string() } else { s }
                        }}
                    </div>
                    <div class="screen-latin">
                        {move || {
                            let s = combined_latin();
                            if s.is_empty() { "Klik aksara".to_string() } else { s }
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
        </div>
    }
}

/// Structured Editorial Case-Study Project Row (alternating scroll reveal).
#[component]
pub fn ProjectShowcaseRow(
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
    let num = format!("{:02}", index + 1);
    let reveal_cls = if index % 2 == 0 {
        "project-row reveal-on-scroll from-left"
    } else {
        "project-row reveal-on-scroll from-right"
    };

    view! {
        <article class=reveal_cls>
            <div class="project-row-left">
                <span class="project-index">{num}</span>
                <span class="project-year">{year_label}</span>
                {project.needs_review.then(|| {
                    view! {
                        <span class="review-pill">
                            {move || get_copy(lang.get()).project_needs_review}
                        </span>
                    }
                })}
            </div>

            <div class="project-row-right">
                <div class="project-row-head">
                    <h3>{project.title}</h3>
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

                <Show when=move || opened.get()>
                    <div class="project-row-body">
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

/// AI Assistant & Pantun Cards inside Dark Band.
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
            <div class="dark-card reveal-on-scroll">
                <div class="card-head">
                    <h3>{move || get_copy(lang.get()).chat_title}</h3>
                </div>
                <p class="card-sub-dark">{move || get_copy(lang.get()).chat_notice}</p>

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
                        class="btn-gold-solid"
                        disabled=move || chat_loading.get() || chat_input.get().trim().is_empty()
                    >
                        {move || get_copy(lang.get()).chat_send}
                    </button>
                </form>
            </div>

            <div class="dark-card reveal-on-scroll">
                <div class="card-head">
                    <h3>{move || get_copy(lang.get()).pantun_title}</h3>
                    <span class="review-pill">"needs_review"</span>
                </div>
                <p class="card-sub-dark">{move || get_copy(lang.get()).pantun_subtitle}</p>

                <div class="chip-row">
                    {["Kopi Lampung", "Python AI", "Krakatau"]
                        .into_iter()
                        .map(|preset| {
                            view! {
                                <button
                                    type="button"
                                    class="suggestion-chip"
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
                        class="btn-gold-solid"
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

/// Guestbook & Direct Contact inside Warm Ivory Band.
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
                <form class="bento-tile form-stack reveal-on-scroll" on:submit=on_guestbook>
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
                    <button type="submit" class="btn-ink-solid" disabled=move || !configured || gb_busy.get()>
                        {move || get_copy(lang.get()).guestbook_submit}
                    </button>
                    {move || match gb_status.get() {
                        Some(Ok(msg)) => Some(view! { <p class="success-banner">{msg}</p> }.into_any()),
                        Some(Err(err)) => Some(view! { <p class="error-banner" role="alert">{err}</p> }.into_any()),
                        None => None,
                    }}
                </form>

                <form class="bento-tile form-stack reveal-on-scroll" on:submit=on_contact>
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
                    <button type="submit" class="btn-ink-solid" disabled=move || !configured || ct_busy.get()>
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
