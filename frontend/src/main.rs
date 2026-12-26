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
    AiPavilion, AksaraByteLab, ContactShore, CredentialsGridWithModal, FilterableIconStack,
    FrostWipePreloader, HeroTapisSnowglobe, Interactive3DCrystalCard, KineticSectionHeading,
    LiveTypewriterRole, ShowcaseProjectsSection, TapisPostcardAbout, WayFlightJourney,
    ZigZagHowIWork,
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
        .match_media("(max-width: 420px) and (pointer: coarse)")
        .ok()
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false);
    prefers_reduced || coarse_tiny
}

#[component]
fn App() -> impl IntoView {
    let (lang, set_lang) = signal(Lang::Id);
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

        // Fire-once IntersectionObserver for .reveal-on-scroll elements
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
            class="site-root"
            class:reduced-motion=move || reduced_motion.get()
            on:mousemove=on_pointer_move
        >
            // Interactive Frost-Wipe Opening Curtain (enjuen signature)
            <FrostWipePreloader
                done=preloader_done
                set_done=set_preloader_done
                lang=lang
                reduced_motion=reduced_motion
            />

            // Fixed Scroll Progress Rail
            <div class="top-progress-track" aria-hidden="true">
                <div
                    class="top-progress-bar"
                    style=move || format!("transform: scaleX({:.4});", scroll_progress.get())
                ></div>
            </div>

            // Tactile Floating Top Navigation
            <header class="navbar-shell">
                <div class="navbar-inner">
                    <a href="#top" class="brand-logo">
                        <span class="hex-crystal-badge" aria-hidden="true">"ꤰ"</span>
                        <span class="brand-wordmark">
                            "Waldi"
                            <span class="brand-dot">"."</span>
                        </span>
                    </a>

                    <nav class="primary-nav" aria-label="Navigasi bagian">
                        <a href="#about">{move || get_copy(lang.get()).nav_about}</a>
                        <a href="#journey">{move || get_copy(lang.get()).nav_journey}</a>
                        <a href="#stack">{move || get_copy(lang.get()).nav_stack}</a>
                        <a href="#projects">{move || get_copy(lang.get()).nav_projects}</a>
                        <a href="#lab">{move || get_copy(lang.get()).nav_lab}</a>
                        <a href="#assistant">{move || get_copy(lang.get()).nav_assistant}</a>
                        <a href="#contact">{move || get_copy(lang.get()).nav_contact}</a>
                    </nav>

                    <div class="nav-right-controls">
                        <div class="lang-pill-group" role="group" aria-label="Pilih bahasa">
                            {[Lang::Id, Lang::En, Lang::Lampung]
                                .into_iter()
                                .map(|opt| {
                                    view! {
                                        <button
                                            type="button"
                                            class="lang-chip"
                                            class:is-active=move || lang.get() == opt
                                            aria-pressed=move || (lang.get() == opt).to_string()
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
                            class="lite-motion-btn"
                            class:is-active=move || reduced_motion.get()
                            aria-pressed=move || reduced_motion.get().to_string()
                            on:click=move |_| set_reduced_motion.update(|v| *v = !*v)
                            title="Toggle reduced motion"
                        >
                            {move || get_copy(lang.get()).motion_lite_label}
                        </button>
                    </div>
                </div>
            </header>

            // ===== HERO STAGE (ENJUEN CENTERED SNOWGLOBE PORTAL + ZAKI SVG ACTIONS) =====
            <section id="top" class="hero-stage">
                // Off-main-thread CSS ambient falling golden sparks & stars
                <div class="hero-starfield" aria-hidden="true">
                    <span class="ambient-spark s1"></span>
                    <span class="ambient-spark s2"></span>
                    <span class="ambient-spark s3"></span>
                    <span class="ambient-spark s4"></span>
                    <span class="ambient-spark s5"></span>
                    <span class="ambient-spark s6"></span>
                    <span class="ambient-spark s7"></span>
                    <span class="ambient-spark s8"></span>
                    <span class="ambient-aksara a1">"ꤰ"</span>
                    <span class="ambient-aksara a2">"ꤱ"</span>
                    <span class="ambient-aksara a3">"ꤾ"</span>
                    <span class="ambient-aksara a4">"ꥁ"</span>
                </div>

                <div class="container hero-center-stack">
                    <HeroTapisSnowglobe lang=lang reduced_motion=reduced_motion />

                    <h1 class="hero-fullname">"Waldi Bahy Hanif Ramadhani"</h1>

                    <LiveTypewriterRole reduced_motion=reduced_motion />

                    <p class="hero-statement">
                        {move || get_copy(lang.get()).hero_lead_prefix}
                        <strong class="hl-emerald">{move || get_copy(lang.get()).hero_lead_hl1}</strong>
                        {move || get_copy(lang.get()).hero_lead_mid}
                        <strong class="hl-crimson">{move || get_copy(lang.get()).hero_lead_hl2}</strong>
                        {move || get_copy(lang.get()).hero_lead_suffix}
                    </p>

                    <Show when=move || lang.get().needs_cultural_review()>
                        <p class="cultural-notice-pill">
                            {move || get_copy(lang.get()).cultural_review_badge}
                        </p>
                    </Show>

                    <div class="hero-cta-pair">
                        <a href="#contact" class="neo-cta cta-emerald">
                            <span>{move || get_copy(lang.get()).hero_cta_contact}</span>
                            {social_icon("send")}
                        </a>
                        <a href="#projects" class="neo-cta cta-outline">
                            <span>{move || get_copy(lang.get()).hero_cta_projects}</span>
                        </a>
                    </div>

                    // Crisp Rounded-Square SVG Social Buttons (zaki-ramadhan signature!)
                    <div class="hero-icon-bar" aria-label="Tautan profil">
                        <a
                            href="https://github.com/WaldiBahyHanif"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="icon-sq-btn"
                            aria-label="GitHub WaldiBahyHanif"
                            title="GitHub"
                        >
                            {social_icon("github")}
                        </a>
                        <a
                            href="https://www.linkedin.com/in/waldi-bahy"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="icon-sq-btn"
                            aria-label="LinkedIn Waldi Bahy"
                            title="LinkedIn"
                        >
                            {social_icon("linkedin")}
                        </a>
                        <a
                            href="mailto:waldibahyhaniframadhani@gmail.com"
                            class="icon-sq-btn"
                            aria-label="Email Waldi"
                            title="Email"
                        >
                            {social_icon("mail")}
                        </a>
                    </div>
                </div>

                // Subtle Lampung Krakatau & Siger geometric horizon silhouette
                <svg class="hero-horizon-svg" viewBox="0 0 1440 96" preserveAspectRatio="none" aria-hidden="true">
                    <path
                        d="M0,96 L0,64 L180,44 L340,72 L520,28 L720,62 L910,22 L1120,66 L1290,38 L1440,68 L1440,96 Z"
                        fill="rgba(14, 20, 34, 0.92)"
                    />
                </svg>
            </section>

            // ===== SECTION 2: POS TAPIS AIR-MAIL POSTCARD ABOUT =====
            <section id="about" class="band band-alt">
                <div class="container">
                    <KineticSectionHeading
                        watermark="TABIK PUN"
                        accent="emerald"
                        scroll_progress=scroll_progress
                        reduced_motion=reduced_motion
                    >
                        {move || get_copy(lang.get()).nav_about}
                    </KineticSectionHeading>

                    <TapisPostcardAbout lang=lang />
                </div>
            </section>

            // ===== SECTION 3: INTERACTIVE FLIGHT ROUTE & MILESTONE TIMELINE =====
            <section id="journey" class="band band-deep">
                <div class="container">
                    <KineticSectionHeading
                        watermark="THE JOURNEY"
                        accent="gold"
                        scroll_progress=scroll_progress
                        reduced_motion=reduced_motion
                    >
                        {move || get_copy(lang.get()).journey_heading}
                    </KineticSectionHeading>

                    <WayFlightJourney lang=lang reduced_motion=reduced_motion />
                </div>
            </section>

            // ===== SECTION 4: FILTERABLE SVG ICON TECH STACK =====
            <section id="stack" class="band band-alt">
                <div class="container">
                    <KineticSectionHeading
                        watermark="CAPABILITIES"
                        accent="emerald"
                        scroll_progress=scroll_progress
                        reduced_motion=reduced_motion
                    >
                        {move || get_copy(lang.get()).stack_heading}
                    </KineticSectionHeading>

                    <FilterableIconStack skills=skills />
                </div>
            </section>

            // ===== SECTION 5: ZIG-ZAG CONNECTED DASHED-LINE WORKFLOW (ZAKI SIGNATURE) =====
            <section id="workflow" class="band band-deep">
                <div class="container">
                    <KineticSectionHeading
                        watermark="HOW I WORK"
                        accent="gold"
                        scroll_progress=scroll_progress
                        reduced_motion=reduced_motion
                    >
                        {move || get_copy(lang.get()).workflow_heading}
                    </KineticSectionHeading>

                    <ZigZagHowIWork />
                </div>
            </section>

            // ===== SECTION 6: FEATURED PROJECTS WITH ARCHITECTURAL SCHEMATICS =====
            <section id="projects" class="band band-alt">
                <div class="container">
                    <KineticSectionHeading
                        watermark="SHIPPED"
                        accent="crimson"
                        scroll_progress=scroll_progress
                        reduced_motion=reduced_motion
                    >
                        {move || get_copy(lang.get()).projects_heading}
                    </KineticSectionHeading>

                    <ShowcaseProjectsSection projects=projects lang=lang />
                </div>
            </section>

            // ===== SECTION 7: INTERACTIVE 3D CRYSTAL & HAD LAMPUNG UTF-8 LAB =====
            <section id="lab" class="band band-deep">
                <div class="container">
                    <KineticSectionHeading
                        watermark="3D × AKSARA"
                        accent="gold"
                        scroll_progress=scroll_progress
                        reduced_motion=reduced_motion
                    >
                        {move || get_copy(lang.get()).lab_section_heading}
                    </KineticSectionHeading>

                    <div class="two-col-panels">
                        <Interactive3DCrystalCard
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
            <section id="credentials" class="band band-alt">
                <div class="container">
                    <KineticSectionHeading
                        watermark="CREDENTIALS"
                        accent="emerald"
                        scroll_progress=scroll_progress
                        reduced_motion=reduced_motion
                    >
                        {move || get_copy(lang.get()).certs_heading}
                    </KineticSectionHeading>

                    <CredentialsGridWithModal lang=lang />
                </div>
            </section>

            // ===== SECTION 9: SERVERLESS AI ASSISTANT & PANTUN =====
            <section id="assistant" class="band band-deep">
                <div class="container">
                    <KineticSectionHeading
                        watermark="ASK & PANTUN"
                        accent="gold"
                        scroll_progress=scroll_progress
                        reduced_motion=reduced_motion
                    >
                        {move || get_copy(lang.get()).ai_heading}
                    </KineticSectionHeading>

                    <AiPavilion lang=lang />
                </div>
            </section>

            // ===== SECTION 10: CONTACT FORM & PUBLIC GUESTBOOK =====
            <section id="contact" class="band band-alt">
                <div class="container">
                    <KineticSectionHeading
                        watermark="LET'S TALK"
                        accent="emerald"
                        scroll_progress=scroll_progress
                        reduced_motion=reduced_motion
                    >
                        {move || get_copy(lang.get()).contact_heading}
                    </KineticSectionHeading>

                    <ContactShore lang=lang />
                </div>
            </section>

            // Footer
            <footer class="site-footer">
                <div class="container footer-inner">
                    <h2 class="footer-headline">{move || get_copy(lang.get()).footer_cta}</h2>
                    <p class="footer-motto">{move || get_copy(lang.get()).footer_motto}</p>
                    <p class="footer-gloss">{move || get_copy(lang.get()).footer_motto_gloss}</p>
                    <div class="footer-bottom-bar">
                        <span>"© 2026 Waldi Bahy Hanif Ramadhani · Built with Rust, Leptos & WebAssembly"</span>
                        <div class="footer-quick-links">
                            <a href="https://github.com/WaldiBahyHanif" target="_blank" rel="noopener noreferrer">"GitHub"</a>
                            <a href="https://www.linkedin.com/in/waldi-bahy" target="_blank" rel="noopener noreferrer">"LinkedIn"</a>
                            <a href="mailto:waldibahyhaniframadhani@gmail.com">"Email"</a>
                        </div>
                    </div>
                </div>
            </footer>

            // Floating Scroll-to-Top Button (enjuen & zaki signature)
            <a
                href="#top"
                class="floating-top-btn"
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
