mod api;
mod components;
mod data;
mod i18n;

use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use crate::api::{fetch_local_projects, fetch_supabase_projects, fetch_supabase_skills};
use crate::components::{
    AiPavilion, AksaraByteLab, ContactShore, FilterableStackBento, GreetingPreloader,
    HeroPortraitCard, ProjectBentoCard, Real3DGeometryCanvas, RotatingRoleTicker,
    WayJourneyTracker,
};
use crate::data::{load_embedded_projects, parse_cv_markdown, Project, Skill, EMBEDDED_CV_MD};
use crate::i18n::{get_copy, Lang, CERTIFICATIONS};

fn detect_reduced_motion() -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    let prefers_reduced = window
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false);
    let coarse_small = window
        .match_media("(max-width: 480px) and (pointer: coarse)")
        .ok()
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false);
    prefers_reduced || coarse_small
}

#[component]
fn App() -> impl IntoView {
    let (lang, set_lang) = signal(Lang::Id);
    let (reduced_motion, set_reduced_motion) = signal(detect_reduced_motion());
    let (scroll_progress, set_scroll_progress) = signal(0.0_f64);
    let (preloader_done, set_preloader_done) = signal(detect_reduced_motion());
    let (pointer_x, set_pointer_x) = signal(600.0_f64);
    let (pointer_y, set_pointer_y) = signal(400.0_f64);

    let cv_profile = parse_cv_markdown(EMBEDDED_CV_MD);
    let (projects, set_projects) = signal::<Vec<Project>>(load_embedded_projects());
    let (skills, set_skills) = signal::<Vec<Skill>>(cv_profile.skills.clone());

    Effect::new(move |_| {
        let code = lang.get().code();
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            if let Some(root) = doc.document_element() {
                let _ = root.set_attribute("lang", code);
            }
        }
    });

    Effect::new(move |_| {
        spawn_local(async move {
            if let Some(live_projects) = fetch_supabase_projects().await {
                set_projects.set(live_projects);
            } else if let Some(local_projects) = fetch_local_projects().await {
                set_projects.set(local_projects);
            }
            if let Some(live_skills) = fetch_supabase_skills().await {
                set_skills.set(live_skills);
            }
        });
    });

    Effect::new(move |_| {
        let Some(window) = web_sys::window() else {
            return;
        };
        let win_clone = window.clone();
        let cb = Closure::<dyn Fn()>::new(move || {
            let scroll_y = win_clone.scroll_y().unwrap_or(0.0);
            let doc_h = win_clone
                .document()
                .and_then(|d| d.document_element())
                .map(|el| el.scroll_height() as f64)
                .unwrap_or(1.0);
            let win_h = win_clone
                .inner_height()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(800.0);
            let max_scroll = (doc_h - win_h).max(1.0);
            set_scroll_progress.set((scroll_y / max_scroll).clamp(0.0, 1.0));
        });
        let _ = window.add_event_listener_with_callback("scroll", cb.as_ref().unchecked_ref());
        cb.forget();

        if let Some(doc) = window.document() {
            let nodes = doc.get_elements_by_class_name("reveal-on-scroll");
            let opts = web_sys::IntersectionObserverInit::new();
            opts.set_threshold(&wasm_bindgen::JsValue::from_f64(0.01));

            let io_cb = Closure::<dyn Fn(Vec<web_sys::IntersectionObserverEntry>)>::new(
                move |entries: Vec<web_sys::IntersectionObserverEntry>| {
                    for entry in entries {
                        if entry.is_intersecting() {
                            let _ = entry.target().class_list().add_1("is-visible");
                        }
                    }
                },
            );
            if let Ok(observer) =
                web_sys::IntersectionObserver::new_with_options(io_cb.as_ref().unchecked_ref(), &opts)
            {
                for i in 0..nodes.length() {
                    if let Some(el) = nodes.item(i) {
                        observer.observe(&el);
                    }
                }
                io_cb.forget();
                std::mem::forget(observer);
            }
        }
    });

    let on_pointer_move = move |ev: web_sys::MouseEvent| {
        if !reduced_motion.get() {
            set_pointer_x.set(ev.client_x() as f64);
            set_pointer_y.set(ev.client_y() as f64);
        }
    };

    view! {
        <div
            class="app-shell"
            class:reduced-motion=move || reduced_motion.get()
            on:mousemove=on_pointer_move
        >
            <div class="ambient-corner-glow" aria-hidden="true"></div>

            <GreetingPreloader
                done=preloader_done
                set_done=set_preloader_done
                reduced_motion=reduced_motion
            />

            // Top Scroll Progress Bar
            <div class="scroll-progress-bar" aria-hidden="true">
                <div
                    class="scroll-progress-fill"
                    style=move || format!("transform: scaleX({:.4});", scroll_progress.get())
                ></div>
            </div>

            // Clean Matte Floating Header (zaki-ramadhan style)
            <header class="top-nav-wrap">
                <div class="top-nav">
                    <a href="#top" class="brand-mark">
                        <span class="brand-glyph" aria-hidden="true">"ꤰ"</span>
                        <span class="brand-text">"Waldi."</span>
                    </a>

                    <nav class="nav-links" aria-label="Navigasi utama">
                        <a href="#journey">{move || get_copy(lang.get()).nav_about}</a>
                        <a href="#stack">"Stack"</a>
                        <a href="#workflow">"Workflow"</a>
                        <a href="#projects">{move || get_copy(lang.get()).nav_projects}</a>
                        <a href="#credentials">"Certs"</a>
                        <a href="#assistant">{move || get_copy(lang.get()).nav_assistant}</a>
                    </nav>

                    <div class="header-controls">
                        <div class="lang-switcher" role="group" aria-label="Pilih bahasa">
                            {[Lang::Id, Lang::En, Lang::Lampung]
                                .into_iter()
                                .map(|option| {
                                    view! {
                                        <button
                                            type="button"
                                            class="lang-btn"
                                            class:is-active=move || lang.get() == option
                                            aria-pressed=move || (lang.get() == option).to_string()
                                            on:click=move |_| set_lang.set(option)
                                        >
                                            {option.label()}
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>
                        <button
                            type="button"
                            class="motion-toggle"
                            class:is-active=move || reduced_motion.get()
                            aria-pressed=move || reduced_motion.get().to_string()
                            on:click=move |_| set_reduced_motion.update(|v| *v = !*v)
                        >
                            {move || get_copy(lang.get()).motion_lite_label}
                        </button>
                    </div>
                </div>
            </header>

            <main class="container main-flow">
                // ===== SECTION 1: SPLIT BENTO HERO (ZAKI SIGNATURE) =====
                <section id="top" class="hero-bento-section">
                    <div class="hero-bento-grid">
                        <div class="bento-card hero-bio-card">
                            <RotatingRoleTicker reduced_motion=reduced_motion />

                            <h1 class="hero-name">
                                "Waldi Bahy "
                                <span class="gold-text">"Hanif Ramadhani"</span>
                            </h1>

                            <p class="hero-desc">{move || get_copy(lang.get()).hero_subtitle}</p>

                            <Show when=move || lang.get().needs_cultural_review()>
                                <p class="review-banner">
                                    {move || get_copy(lang.get()).cultural_review_badge}
                                </p>
                            </Show>

                            <div class="hero-cta-row">
                                <a href="#projects" class="btn-emerald">
                                    {move || get_copy(lang.get()).hero_cta_projects}
                                </a>
                                <a href="#assistant" class="btn-ghost">
                                    {move || get_copy(lang.get()).hero_cta_chat}
                                </a>
                            </div>

                            <div class="social-tiles">
                                <a href="https://github.com/WaldiBahyHanif" target="_blank" rel="noopener noreferrer" class="social-pill">"GitHub ↗"</a>
                                <a href="https://www.linkedin.com/in/waldi-bahy" target="_blank" rel="noopener noreferrer" class="social-pill">"LinkedIn ↗"</a>
                                <a href="mailto:waldibahyhaniframadhani@gmail.com" class="social-pill">"Email ↗"</a>
                            </div>
                        </div>

                        <HeroPortraitCard reduced_motion=reduced_motion />
                    </div>

                    <div class="kpi-strip">
                        <div class="bento-card kpi-box">
                            <strong>"UTY '24"</strong>
                            <span>"S1 Informatika"</span>
                        </div>
                        <div class="bento-card kpi-box">
                            <strong>"Asah 2026"</strong>
                            <span>"Dicoding × GoTo"</span>
                        </div>
                        <div class="bento-card kpi-box">
                            <strong>"5"</strong>
                            <span>"Dicoding Certifications"</span>
                        </div>
                        <div class="bento-card kpi-box">
                            <strong>"15+"</strong>
                            <span>"AI, Backend & Systems"</span>
                        </div>
                    </div>
                </section>

                // ===== SECTION 2: INTERACTIVE "WAY" JOURNEY TRACKER (ENJUEN SIGNATURE) =====
                <section id="journey" class="flow-section">
                    <div class="section-header reveal-on-scroll">
                        <span class="section-eyebrow">"01 · JOURNEY"</span>
                        <h2>"Educational & Engineering Journey"</h2>
                    </div>
                    <WayJourneyTracker lang=lang />
                </section>

                // ===== SECTION 3: FILTERABLE TECH STACK WITH COUNTS (ZAKI SIGNATURE) =====
                <section id="stack" class="flow-section">
                    <div class="section-header reveal-on-scroll">
                        <span class="section-eyebrow">"02 · CAPABILITIES"</span>
                        <h2>{move || get_copy(lang.get()).skills_label}</h2>
                    </div>
                    <FilterableStackBento lang=lang skills=skills />
                </section>

                // ===== SECTION 4: CONNECTED DASHED-LINE "HOW I WORK" (ZAKI SIGNATURE) =====
                <section id="workflow" class="flow-section">
                    <div class="section-header reveal-on-scroll">
                        <span class="section-eyebrow">"03 · PROCESS"</span>
                        <h2>"How I Build Systems"</h2>
                    </div>
                    <div class="bento-card workflow-bento reveal-on-scroll">
                        <div class="workflow-pipeline">
                            <div class="wf-node">
                                <span class="wf-step-num">"01"</span>
                                <strong>"Architecture & RLS"</strong>
                                <p>"Merancang kontrak API, skema SQL, dan keamanan akses sejak awal."</p>
                            </div>
                            <div class="wf-connector" aria-hidden="true"></div>
                            <div class="wf-node">
                                <span class="wf-step-num">"02"</span>
                                <strong>"AI & Back-End"</strong>
                                <p>"Pipeline Python/TensorFlow, model serving REST API, dan integrasi Gen AI."</p>
                            </div>
                            <div class="wf-connector" aria-hidden="true"></div>
                            <div class="wf-node">
                                <span class="wf-step-num">"03"</span>
                                <strong>"Rust / WASM UI"</strong>
                                <p>"Antarmuka Leptos CSR ringan (< 200KB gzip) dengan animasi 60fps."</p>
                            </div>
                            <div class="wf-connector" aria-hidden="true"></div>
                            <div class="wf-node">
                                <span class="wf-step-num">"04"</span>
                                <strong>"CI/CD & Ship"</strong>
                                <p>"Pengujian otomatis, GitHub Actions, dan deploy serverless ke Vercel."</p>
                            </div>
                        </div>
                    </div>
                </section>

                // ===== SECTION 5: 3D INTERACTIVE CANVAS & AKSARA LAMPUNG LAB =====
                <section id="lab" class="flow-section">
                    <div class="section-header reveal-on-scroll">
                        <span class="section-eyebrow">"04 · INTERACTIVE 3D × LAMPUNG LAB"</span>
                        <h2>"Real-Time 3D WebAssembly & Had Lampung"</h2>
                    </div>
                    <div class="two-col-grid">
                        <div class="bento-card canvas-card reveal-on-scroll">
                            <span class="section-eyebrow">"RUST / WASM · 60FPS 3D PROJECTION"</span>
                            <h3>"Interactive 3D Icosahedron"</h3>
                            <p class="card-sub">"Gerakkan kursor atau scroll halaman untuk memutar geometri 3D secara real-time."</p>
                            <div class="canvas-stage">
                                <Real3DGeometryCanvas
                                    reduced_motion=reduced_motion
                                    pointer_x=pointer_x
                                    pointer_y=pointer_y
                                    scroll_progress=scroll_progress
                                />
                            </div>
                        </div>

                        <AksaraByteLab lang=lang />
                    </div>
                </section>

                // ===== SECTION 6: SELECTED PROJECTS =====
                <section id="projects" class="flow-section">
                    <div class="section-header reveal-on-scroll">
                        <span class="section-eyebrow">"05 · SELECTED WORKS"</span>
                        <h2>{move || get_copy(lang.get()).section_projects_title}</h2>
                    </div>
                    <div class="projects-bento-grid">
                        <For
                            each=move || projects.get().into_iter().enumerate()
                            key=|(_, p)| p.id.clone()
                            children=move |(idx, project)| {
                                view! { <ProjectBentoCard index=idx project=project lang=lang /> }
                            }
                        />
                    </div>
                </section>

                // ===== SECTION 7: CREDENTIALS I'VE EARNED (ZAKI SIGNATURE) =====
                <section id="credentials" class="flow-section">
                    <div class="section-header reveal-on-scroll">
                        <span class="section-eyebrow">"06 · CREDENTIALS"</span>
                        <h2>{move || get_copy(lang.get()).certs_label}</h2>
                    </div>
                    <div class="certs-bento-grid">
                        {CERTIFICATIONS
                            .iter()
                            .enumerate()
                            .map(|(i, cert)| {
                                view! {
                                    <div class="bento-card cert-bento-card reveal-on-scroll">
                                        <span class="cert-idx">{format!("{:02}", i + 1)}</span>
                                        <h3>{*cert}</h3>
                                        <span class="cert-issuer">"Dicoding Indonesia · Verified Track"</span>
                                    </div>
                                }
                            })
                            .collect_view()}
                    </div>
                </section>

                // ===== SECTION 8: AI ASSISTANT, PANTUN & CONTACT =====
                <section id="assistant" class="flow-section">
                    <div class="section-header reveal-on-scroll">
                        <span class="section-eyebrow">"07 · SERVERLESS AI & BALAI ADAT"</span>
                        <h2>{move || get_copy(lang.get()).section_ai_title}</h2>
                    </div>
                    <AiPavilion lang=lang />
                </section>

                <section id="contact" class="flow-section">
                    <div class="section-header reveal-on-scroll">
                        <span class="section-eyebrow">"08 · CONNECT"</span>
                        <h2>{move || get_copy(lang.get()).section_contact_title}</h2>
                    </div>
                    <ContactShore lang=lang />
                </section>
            </main>

            <footer class="site-footer">
                <p class="footer-motto">{move || get_copy(lang.get()).footer_motto}</p>
                <p class="footer-gloss">{move || get_copy(lang.get()).footer_motto_gloss}</p>
                <div class="footer-links">
                    <a href="mailto:waldibahyhaniframadhani@gmail.com">"waldibahyhaniframadhani@gmail.com"</a>
                    <span>"·"</span>
                    <a href="https://github.com/WaldiBahyHanif" target="_blank" rel="noopener noreferrer">"GitHub"</a>
                    <span>"·"</span>
                    <a href="https://www.linkedin.com/in/waldi-bahy" target="_blank" rel="noopener noreferrer">"LinkedIn"</a>
                </div>
            </footer>
        </div>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
