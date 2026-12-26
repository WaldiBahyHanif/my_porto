mod api;
mod components;
mod data;
mod i18n;
mod icons;

use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use crate::api::{fetch_local_projects, fetch_supabase_projects, fetch_supabase_skills};
use crate::components::{
    AiPavilion, AksaraByteLab, AuroraAboutSection, ColorfulProjectsGallery, ContactShore,
    CredentialsGridWithModal, DualKineticMarquee, FluidAuroraStreamCanvas, FluidSectionHeader,
    FluidWaveWorkflow, InteractiveWayRiverJourney, LiquidGlassHeroSculpture, LiveTypewriterRole,
    Prismatic3DLabCard, PrismaticStackShowcase, SilkAuroraPreloader,
};
use crate::data::{load_embedded_projects, parse_cv_markdown, Project, Skill, EMBEDDED_CV_MD};
use crate::i18n::{get_copy, Lang};
use crate::icons::social_icon;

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
    let coarse_tiny = window
        .match_media("(max-width: 400px) and (pointer: coarse)")
        .ok()
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false);
    prefers_reduced || coarse_tiny
}

#[component]
fn App() -> impl IntoView {
    let (lang, set_lang) = signal(Lang::Id);
    // Default to Vivid Prismatic Day Aurora (colorful, airy, non-brutalist!) with 1-click Cosmic Night Aurora toggle
    let (dark_mode, set_dark_mode) = signal(false);
    let (reduced_motion, set_reduced_motion) = signal(detect_reduced_motion());
    let (scroll_progress, set_scroll_progress) = signal(0.0_f64);
    let (preloader_done, set_preloader_done) = signal(detect_reduced_motion());
    let (pointer_x, set_pointer_x) = signal(640.0_f64);
    let (pointer_y, set_pointer_y) = signal(380.0_f64);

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
            opts.set_threshold(&wasm_bindgen::JsValue::from_f64(0.04));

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
            class="aurora-app"
            class:theme-dark={move || dark_mode.get()}
            class:reduced-motion={move || reduced_motion.get()}
            on:mousemove=on_pointer_move
        >
            // Fixed Breathing Multi-Color Aurora Mesh Orbs (pure GPU off-main-thread CSS)
            <div class="ambient-aurora-mesh" aria-hidden="true">
                <div class="mesh-orb orb-sky"></div>
                <div class="mesh-orb orb-violet"></div>
                <div class="mesh-orb orb-rose"></div>
                <div class="mesh-orb orb-amber"></div>
            </div>

            // Interactive 60fps Flowing "Way" Silk Ribbons & Bokeh Fireflies
            <FluidAuroraStreamCanvas
                dark_mode=dark_mode
                reduced_motion=reduced_motion
                pointer_x=pointer_x
                pointer_y=pointer_y
                scroll_progress=scroll_progress
            />

            // Smooth Silk Opening Curtain
            <SilkAuroraPreloader
                done=preloader_done
                set_done=set_preloader_done
                reduced_motion=reduced_motion
            />

            // Top Rainbow Scroll Progress Ribbon
            <div class="aurora-scroll-track" aria-hidden="true">
                <div
                    class="aurora-scroll-fill"
                    style=move || format!("transform: scaleX({:.4});", scroll_progress.get())
                ></div>
            </div>

            // Floating Frosted Glass Pill Header
            <header class="glass-header-wrap">
                <div class="glass-navbar">
                    <a href="#top" class="glass-brand">
                        <span class="brand-prism-gem" aria-hidden="true">"ꤰ"</span>
                        <span class="brand-name">
                            "Waldi"
                            <span class="brand-gradient-dot">"."</span>
                        </span>
                    </a>

                    <nav class="glass-nav-links" aria-label="Navigasi utama">
                        <a href="#about">{move || get_copy(lang.get()).nav_about}</a>
                        <a href="#journey">{move || get_copy(lang.get()).nav_journey}</a>
                        <a href="#stack">{move || get_copy(lang.get()).nav_stack}</a>
                        <a href="#projects">{move || get_copy(lang.get()).nav_projects}</a>
                        <a href="#lab">{move || get_copy(lang.get()).nav_lab}</a>
                        <a href="#assistant">{move || get_copy(lang.get()).nav_assistant}</a>
                        <a href="#contact">{move || get_copy(lang.get()).nav_contact}</a>
                    </nav>

                    <div class="glass-nav-controls">
                        <div class="glass-lang-switch" role="group" aria-label="Pilih bahasa">
                            {[Lang::Id, Lang::En, Lang::Lampung]
                                .into_iter()
                                .map(|opt| {
                                    view! {
                                        <button
                                            type="button"
                                            class="lang-pill"
                                            class:is-active={move || lang.get() == opt}
                                            aria-pressed={move || (lang.get() == opt).to_string()}
                                            on:click=move |_| set_lang.set(opt)
                                        >
                                            {opt.label()}
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>

                        <button
                            type="button"
                            class="theme-orb-btn"
                            aria-label="Ganti tema warna Aurora"
                            title="Switch Day / Cosmic Aurora"
                            on:click=move |_| set_dark_mode.update(|d| *d = !*d)
                        >
                            {move || if dark_mode.get() { social_icon("sun") } else { social_icon("moon") }}
                        </button>

                        <button
                            type="button"
                            class="lite-pill-btn"
                            class:is-active={move || reduced_motion.get()}
                            aria-pressed={move || reduced_motion.get().to_string()}
                            on:click=move |_| set_reduced_motion.update(|v| *v = !*v)
                        >
                            {move || get_copy(lang.get()).motion_lite_label}
                        </button>
                    </div>
                </div>
            </header>

            <main class="content-flow">
                // ===== HERO: ASYMMETRIC FLUID SPLIT + LIQUID GLASS PORTRAIT SCULPTURE =====
                <section id="top" class="aurora-hero-section">
                    <div class="container hero-split-grid">
                        <div class="hero-copy-col">
                            <div class="live-status-capsule">
                                <span class="pulse-emerald-dot" aria-hidden="true"></span>
                                <span>"Open to Collaborate · AI & Back-End Engineering"</span>
                            </div>

                            <h1 class="hero-display-title">
                                "Waldi Bahy "
                                <span class="flowing-gradient-text">"Hanif Ramadhani"</span>
                            </h1>

                            <LiveTypewriterRole reduced_motion=reduced_motion />

                            <p class="hero-lead-copy">
                                {move || get_copy(lang.get()).hero_lead_prefix}
                                <strong class="gradient-inline-hl">{move || get_copy(lang.get()).hero_lead_hl1}</strong>
                                {move || get_copy(lang.get()).hero_lead_mid}
                                <strong class="gradient-inline-warm">{move || get_copy(lang.get()).hero_lead_hl2}</strong>
                                {move || get_copy(lang.get()).hero_lead_suffix}
                            </p>

                            <Show when=move || lang.get().needs_cultural_review()>
                                <p class="cultural-glass-banner">
                                    {move || get_copy(lang.get()).cultural_review_badge}
                                </p>
                            </Show>

                            <div class="hero-actions-row">
                                <a href="#contact" class="aurora-btn btn-primary">
                                    <span>{move || get_copy(lang.get()).hero_cta_contact}</span>
                                    {social_icon("send")}
                                </a>
                                <a href="#projects" class="aurora-btn btn-glass">
                                    <span>{move || get_copy(lang.get()).hero_cta_projects}</span>
                                </a>
                            </div>

                            <div class="hero-social-orbs" aria-label="Tautan sosial">
                                <a
                                    href="https://github.com/WaldiBahyHanif"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="glass-social-orb"
                                    aria-label="GitHub"
                                    title="GitHub"
                                >
                                    {social_icon("github")}
                                </a>
                                <a
                                    href="https://www.linkedin.com/in/waldi-bahy"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="glass-social-orb"
                                    aria-label="LinkedIn"
                                    title="LinkedIn"
                                >
                                    {social_icon("linkedin")}
                                </a>
                                <a
                                    href="mailto:waldibahyhaniframadhani@gmail.com"
                                    class="glass-social-orb"
                                    aria-label="Email"
                                    title="Email"
                                >
                                    {social_icon("mail")}
                                </a>
                            </div>
                        </div>

                        <div class="hero-visual-col">
                            <LiquidGlassHeroSculpture reduced_motion=reduced_motion />
                        </div>
                    </div>
                </section>

                // ===== COUNTER-SCROLLING COLORFUL GLASS MARQUEE RIBBONS =====
                <DualKineticMarquee />

                // ===== SECTION 2: GLASSMORPHIC STORY & COLORFUL METRICS =====
                <section id="about" class="flow-band">
                    <div class="container">
                        <FluidSectionHeader eyebrow="01 · PROFILE & ROOTS" tone="violet">
                            {move || get_copy(lang.get()).nav_about}
                        </FluidSectionHeader>

                        <AuroraAboutSection lang=lang reduced_motion=reduced_motion />
                    </div>
                </section>

                // ===== SECTION 3: INTERACTIVE "WAY" RIVER STREAM & SCROLL-SCRUBBED TIMELINE =====
                <section id="journey" class="flow-band">
                    <div class="container">
                        <FluidSectionHeader eyebrow="02 · ALIRAN PERJALANAN (WAY)" tone="cyan">
                            {move || get_copy(lang.get()).journey_heading}
                        </FluidSectionHeader>

                        <InteractiveWayRiverJourney
                            lang=lang
                            reduced_motion=reduced_motion
                            scroll_progress=scroll_progress
                        />
                    </div>
                </section>

                // ===== SECTION 4: PRISMATIC FILTERABLE TECH STACK =====
                <section id="stack" class="flow-band">
                    <div class="container">
                        <FluidSectionHeader eyebrow="03 · TECHNICAL CAPABILITIES" tone="rose">
                            {move || get_copy(lang.get()).stack_heading}
                        </FluidSectionHeader>

                        <PrismaticStackShowcase skills=skills reduced_motion=reduced_motion />
                    </div>
                </section>

                // ===== SECTION 5: FLOWING S-WAVE ENGINEERING WORKFLOW =====
                <section id="workflow" class="flow-band">
                    <div class="container">
                        <FluidSectionHeader eyebrow="04 · ENGINEERING FLOW" tone="amber">
                            {move || get_copy(lang.get()).workflow_heading}
                        </FluidSectionHeader>

                        <FluidWaveWorkflow reduced_motion=reduced_motion />
                    </div>
                </section>

                // ===== SECTION 6: COLORFUL FEATURED PROJECTS =====
                <section id="projects" class="flow-band">
                    <div class="container">
                        <FluidSectionHeader eyebrow="05 · FEATURED SYSTEMS" tone="violet">
                            {move || get_copy(lang.get()).projects_heading}
                        </FluidSectionHeader>

                        <ColorfulProjectsGallery
                            projects=projects
                            lang=lang
                            reduced_motion=reduced_motion
                        />
                    </div>
                </section>

                // ===== SECTION 7: PRISMATIC 3D SCULPTURE & AKSARA LAMPUNG LAB =====
                <section id="lab" class="flow-band">
                    <div class="container">
                        <FluidSectionHeader eyebrow="06 · PRISMATIC 3D × HAD LAMPUNG" tone="cyan">
                            {move || get_copy(lang.get()).lab_section_heading}
                        </FluidSectionHeader>

                        <div class="dual-glass-grid">
                            <Prismatic3DLabCard
                                reduced_motion=reduced_motion
                                pointer_x=pointer_x
                                pointer_y=pointer_y
                                scroll_progress=scroll_progress
                            />
                            <AksaraByteLab lang=lang />
                        </div>
                    </div>
                </section>

                // ===== SECTION 8: VERIFIED DICODING CREDENTIALS =====
                <section id="credentials" class="flow-band">
                    <div class="container">
                        <FluidSectionHeader eyebrow="07 · VERIFIED CREDENTIALS" tone="emerald">
                            {move || get_copy(lang.get()).certs_heading}
                        </FluidSectionHeader>

                        <CredentialsGridWithModal lang=lang reduced_motion=reduced_motion />
                    </div>
                </section>

                // ===== SECTION 9: SERVERLESS AI ASSISTANT & PANTUN =====
                <section id="assistant" class="flow-band">
                    <div class="container">
                        <FluidSectionHeader eyebrow="08 · SERVERLESS GEMINI & PANTUN" tone="rose">
                            {move || get_copy(lang.get()).ai_heading}
                        </FluidSectionHeader>

                        <AiPavilion lang=lang />
                    </div>
                </section>

                // ===== SECTION 10: CONTACT & PUBLIC GUESTBOOK =====
                <section id="contact" class="flow-band">
                    <div class="container">
                        <FluidSectionHeader eyebrow="09 · CONNECT & GUESTBOOK" tone="violet">
                            {move || get_copy(lang.get()).contact_heading}
                        </FluidSectionHeader>

                        <ContactShore lang=lang />
                    </div>
                </section>
            </main>

            <footer class="glass-footer">
                <div class="container footer-glass-box">
                    <h2 class="footer-cta-title">{move || get_copy(lang.get()).footer_cta}</h2>
                    <p class="footer-lampung-motto">{move || get_copy(lang.get()).footer_motto}</p>
                    <p class="footer-lampung-gloss">{move || get_copy(lang.get()).footer_motto_gloss}</p>
                    <div class="footer-meta-row">
                        <span>"© 2026 Waldi Bahy Hanif Ramadhani · Rust, Leptos & WebAssembly"</span>
                        <div class="footer-links-inline">
                            <a href="https://github.com/WaldiBahyHanif" target="_blank" rel="noopener noreferrer">"GitHub"</a>
                            <a href="https://www.linkedin.com/in/waldi-bahy" target="_blank" rel="noopener noreferrer">"LinkedIn"</a>
                            <a href="mailto:waldibahyhaniframadhani@gmail.com">"Email"</a>
                        </div>
                    </div>
                </div>
            </footer>

            <a
                href="#top"
                class="aurora-top-fab"
                class:is-shown={move || scroll_progress.get() > 0.1}
                aria-label="Kembali ke atas"
                title="Back to top"
            >
                {social_icon("arrow-up")}
            </a>
        </div>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
