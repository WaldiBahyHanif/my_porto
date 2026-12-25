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
    AiPavilion, AksaraByteLab, ContactShore, DeveloperLanyard3D, FilterableStackBento,
    GreetingPreloader, HeroShellBar, KrakatauParallaxHeroBg, MarqueeRibbon, PeekingSigerBot,
    ProjectFolderCard, TypingRoleTicker,
};
use crate::data::{load_embedded_projects, parse_cv_markdown, Project, Skill, EMBEDDED_CV_MD};
use crate::i18n::{get_copy, Lang};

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
    let (eye_dx, set_eye_dx) = signal(0.0_f64);
    let (eye_dy, set_eye_dy) = signal(0.0_f64);

    let cv_profile = parse_cv_markdown(EMBEDDED_CV_MD);
    let (projects, set_projects) = signal::<Vec<Project>>(load_embedded_projects());
    let (skills, set_skills) = signal::<Vec<Skill>>(cv_profile.skills.clone());
    let (from_supabase, set_from_supabase) = signal(false);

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
                set_from_supabase.set(true);
            } else if let Some(local_projects) = fetch_local_projects().await {
                set_projects.set(local_projects);
            }
            if let Some(live_skills) = fetch_supabase_skills().await {
                set_skills.set(live_skills);
                set_from_supabase.set(true);
            }
        });
    });

    // Scroll progress listener + IntersectionObserver for staggered scroll reveals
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
                .unwrap_or(1.0);
            let max_scroll = (doc_h - win_h).max(1.0);
            set_scroll_progress.set((scroll_y / max_scroll).clamp(0.0, 1.0));
        });
        let _ = window.add_event_listener_with_callback("scroll", cb.as_ref().unchecked_ref());
        cb.forget();

        // IntersectionObserver for .reveal-on-scroll
        if let Some(doc) = window.document() {
            let nodes = doc.get_elements_by_class_name("reveal-on-scroll");
            let opts = web_sys::IntersectionObserverInit::new();
            opts.set_threshold(&wasm_bindgen::JsValue::from_f64(0.12));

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

    // Global mouse tracker for Siger-Bot eye pupils
    let on_pointer_move = move |ev: web_sys::MouseEvent| {
        if reduced_motion.get() {
            return;
        }
        if let Some(win) = web_sys::window() {
            let w = win.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1200.0);
            let h = win.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0);
            let nx = ((ev.client_x() as f64 / w) * 2.0 - 1.0).clamp(-1.0, 1.0);
            let ny = ((ev.client_y() as f64 / h) * 2.0 - 1.0).clamp(-1.0, 1.0);
            set_eye_dx.set(nx * 2.8);
            set_eye_dy.set(ny * 2.4);
        }
    };

    let education = cv_profile.education.clone();
    let experience = cv_profile.experience.clone();
    let contact_items = cv_profile.contact.clone();
    let owner_name = cv_profile.name.clone();
    let owner_bio = cv_profile.bio.clone();

    view! {
        <div
            class="app-shell"
            class:reduced-motion=move || reduced_motion.get()
            on:mousemove=on_pointer_move
        >
            <GreetingPreloader
                done=preloader_done
                set_done=set_preloader_done
                reduced_motion=reduced_motion
            />

            // Floating Glass Pill Navbar
            <header class="floating-nav-wrap">
                <div class="floating-nav">
                    <a href="#top" class="brand-mark">
                        <span class="brand-glyph" aria-hidden="true">"ꤰ"</span>
                        <span class="brand-text">"MY_PORTO"</span>
                    </a>

                    <nav class="nav-links" aria-label="Navigasi utama">
                        <a href="#studio">{move || get_copy(lang.get()).nav_lab}</a>
                        <a href="#projects">{move || get_copy(lang.get()).nav_projects}</a>
                        <a href="#assistant">{move || get_copy(lang.get()).nav_assistant}</a>
                        <a href="#contact">{move || get_copy(lang.get()).nav_contact}</a>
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

            // ===== BAND 1: SCENIC KRAKATAU PARALLAX HERO + 3D LANYARD =====
            <section id="top" class="band-hero">
                <KrakatauParallaxHeroBg
                    scroll_progress=scroll_progress
                    reduced_motion=reduced_motion
                />

                <div class="container hero-grid">
                    <div class="hero-copy">
                        <TypingRoleTicker reduced_motion=reduced_motion />

                        <h1 class="hero-title">
                            {move || get_copy(lang.get()).hero_title_prefix}
                            <span class="hero-accent">
                                " " {move || get_copy(lang.get()).hero_title_accent}
                            </span>
                        </h1>

                        <div class="floating-pills" aria-label="Peran dan keahlian utama">
                            <span class="pill-sticker st-cyan">"RUST & WASM"</span>
                            <span class="pill-sticker st-mint">"FULL-STACK"</span>
                            <span class="pill-sticker st-gold">"LAMPUNG ✦"</span>
                            <span class="pill-sticker st-crimson">"OPEN TO WORK"</span>
                        </div>

                        <p class="hero-subtitle">{move || get_copy(lang.get()).hero_subtitle}</p>

                        <Show when=move || lang.get().needs_cultural_review()>
                            <p class="review-banner">
                                {move || get_copy(lang.get()).cultural_review_badge}
                            </p>
                        </Show>

                        <div class="hero-actions">
                            <a href="#projects" class="btn-brutal-gold">
                                {move || get_copy(lang.get()).hero_cta_projects}
                            </a>
                            <a href="#assistant" class="btn-glass-cyan">
                                {move || get_copy(lang.get()).hero_cta_chat}
                            </a>
                        </div>

                        <HeroShellBar
                            owner_name=owner_name.clone()
                            skills=skills
                            projects=projects
                        />
                    </div>

                    <DeveloperLanyard3D
                        lang=lang
                        owner_name=owner_name.clone()
                        reduced_motion=reduced_motion
                    />
                </div>
            </section>

            <MarqueeRibbon reduced_motion=reduced_motion />

            // ===== BAND 2: WARM IVORY NEO-BRUTALIST STUDIO BENTO =====
            <section id="studio" class="band-light">
                <div class="container">
                    <div class="section-head reveal-on-scroll">
                        <p class="kicker-light">{move || get_copy(lang.get()).section_bento_kicker}</p>
                        <h2 class="title-light">{move || get_copy(lang.get()).section_bento_title}</h2>
                    </div>

                    <div class="bento-top-grid">
                        <div class="brutal-card card-cream reveal-on-scroll">
                            <div class="brutal-head">
                                <h3>{owner_name}</h3>
                                <span class="brutal-tag tag-cobalt">"PROFILE.MD"</span>
                            </div>
                            <p class="brutal-bio">{owner_bio}</p>
                            <div class="cv-columns">
                                <div>
                                    <h4 class="brutal-subhead">{move || get_copy(lang.get()).education_label}</h4>
                                    <ul class="brutal-list">
                                        {education
                                            .into_iter()
                                            .map(|item| view! { <li>{item}</li> })
                                            .collect_view()}
                                    </ul>
                                </div>
                                <div>
                                    <h4 class="brutal-subhead">{move || get_copy(lang.get()).experience_label}</h4>
                                    <ul class="brutal-list">
                                        {experience
                                            .into_iter()
                                            .map(|item| view! { <li>{item}</li> })
                                            .collect_view()}
                                    </ul>
                                </div>
                            </div>
                            {(!contact_items.is_empty()).then(|| {
                                view! {
                                    <ul class="contact-inline-light">
                                        {contact_items
                                            .into_iter()
                                            .map(|c| view! { <li>{c}</li> })
                                            .collect_view()}
                                    </ul>
                                }
                            })}
                        </div>

                        <FilterableStackBento
                            lang=lang
                            skills=skills
                            from_supabase=from_supabase
                        />
                    </div>

                    <div class="brutal-card card-workflow reveal-on-scroll">
                        <h3 class="workflow-heading">{move || get_copy(lang.get()).workflow_title}</h3>
                        <div class="workflow-pipeline">
                            <div class="wf-step">
                                <span class="wf-num wf-c1">"01"</span>
                                <strong>"Architect"</strong>
                                <span>"API Contract & RLS"</span>
                            </div>
                            <div class="wf-dash" aria-hidden="true"></div>
                            <div class="wf-step">
                                <span class="wf-num wf-c2">"02"</span>
                                <strong>"Rust / WASM"</strong>
                                <span>"Leptos CSR < 200KB"</span>
                            </div>
                            <div class="wf-dash" aria-hidden="true"></div>
                            <div class="wf-step">
                                <span class="wf-num wf-c3">"03"</span>
                                <strong>"Culture Craft"</strong>
                                <span>"Tapis & Had Lampung"</span>
                            </div>
                            <div class="wf-dash" aria-hidden="true"></div>
                            <div class="wf-step">
                                <span class="wf-num wf-c4">"04"</span>
                                <strong>"Edge Ship"</strong>
                                <span>"CI/CD & Vercel Prod"</span>
                            </div>
                        </div>
                    </div>

                    <AksaraByteLab lang=lang />
                </div>
            </section>

            // ===== BAND 3: DEEP STUDIO DARK — TAP-TO-OPEN FOLDERS & AI CONSOLE =====
            <section id="projects" class="band-dark">
                <div class="container">
                    <div class="section-head reveal-on-scroll">
                        <p class="kicker-dark">{move || get_copy(lang.get()).section_projects_kicker}</p>
                        <h2 class="title-dark">{move || get_copy(lang.get()).section_projects_title}</h2>
                    </div>

                    <div class="folders-grid">
                        <For
                            each=move || projects.get()
                            key=|p| p.id.clone()
                            children=move |project| {
                                view! { <ProjectFolderCard project=project lang=lang /> }
                            }
                        />
                    </div>

                    <div id="assistant" class="ai-divider">
                        <div class="section-head reveal-on-scroll">
                            <p class="kicker-dark kicker-cyan">{move || get_copy(lang.get()).section_ai_kicker}</p>
                            <h2 class="title-dark">{move || get_copy(lang.get()).section_ai_title}</h2>
                        </div>
                        <AiPavilion lang=lang />
                    </div>
                </div>
            </section>

            // ===== BAND 4: WARM LIGHT PESISIR — GUESTBOOK & CONTACT =====
            <section id="contact" class="band-light band-contact">
                <div class="container">
                    <div class="section-head reveal-on-scroll">
                        <p class="kicker-light">{move || get_copy(lang.get()).section_contact_kicker}</p>
                        <h2 class="title-light">{move || get_copy(lang.get()).section_contact_title}</h2>
                    </div>
                    <ContactShore lang=lang />
                </div>
            </section>

            <footer class="site-footer">
                <p class="footer-motto">{move || get_copy(lang.get()).footer_motto}</p>
                <p class="footer-gloss">{move || get_copy(lang.get()).footer_motto_gloss}</p>
                <p class="footer-tech">"RUST · LEPTOS CSR · WASM32 · VERCEL · SUPABASE"</p>
            </footer>

            <PeekingSigerBot eye_dx=eye_dx eye_dy=eye_dy />
        </div>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
