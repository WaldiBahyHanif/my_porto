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
    ProjectFolderCard, Real3DGeometryCanvas, ScrollDrivenMotionBands, TypingRoleTicker,
    WaldiPortraitStage,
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
                .unwrap_or(1.0);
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

    let education = cv_profile.education.clone();
    let experience = cv_profile.experience.clone();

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

            // Top Scroll Progress Bar
            <div class="scroll-progress-bar" aria-hidden="true">
                <div
                    class="scroll-progress-fill"
                    style=move || format!("transform: scaleX({:.4});", scroll_progress.get())
                ></div>
            </div>

            // Floating Pill Navbar
            <header class="floating-nav-wrap">
                <div class="floating-nav">
                    <a href="#top" class="brand-mark">
                        <span class="brand-glyph" aria-hidden="true">"ꤰ"</span>
                        <span class="brand-text">"WALDI.DEV"</span>
                    </a>

                    <nav class="nav-links" aria-label="Navigasi utama">
                        <a href="#about">{move || get_copy(lang.get()).nav_about}</a>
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

            // ===== ACT 1 (LIGHT): WALDI REAL PORTRAIT + REAL 3D WIREFRAME SCULPTURE =====
            <section id="top" class="band-light hero-band">
                <div class="container hero-grid">
                    <div class="hero-copy">
                        <TypingRoleTicker reduced_motion=reduced_motion />

                        <h1 class="hero-title">
                            "Waldi Bahy"
                            <span class="hero-accent">"Hanif Ramadhani."</span>
                        </h1>

                        <p class="hero-subtitle">{move || get_copy(lang.get()).hero_subtitle}</p>

                        <Show when=move || lang.get().needs_cultural_review()>
                            <p class="review-banner">
                                {move || get_copy(lang.get()).cultural_review_badge}
                            </p>
                        </Show>

                        <div class="hero-actions">
                            <a href="#projects" class="btn-ink-solid">
                                {move || get_copy(lang.get()).hero_cta_projects}
                            </a>
                            <a href="#assistant" class="btn-outline">
                                {move || get_copy(lang.get()).hero_cta_chat}
                            </a>
                            <a
                                href="https://github.com/WaldiBahyHanif"
                                target="_blank"
                                rel="noopener noreferrer"
                                class="btn-link"
                            >
                                "GitHub ↗"
                            </a>
                            <a
                                href="https://www.linkedin.com/in/waldi-bahy"
                                target="_blank"
                                rel="noopener noreferrer"
                                class="btn-link"
                            >
                                "LinkedIn ↗"
                            </a>
                        </div>
                    </div>

                    <WaldiPortraitStage
                        reduced_motion=reduced_motion
                        pointer_x=pointer_x
                        pointer_y=pointer_y
                        scroll_progress=scroll_progress
                    />
                </div>
            </section>

            // SCROLL-DRIVEN COUNTER-MOVING KINETIC MOTION GRAPHICS BANDS
            <ScrollDrivenMotionBands
                scroll_progress=scroll_progress
                reduced_motion=reduced_motion
            />

            // ===== ACT 2 (LIGHT): PROFILE, EXPERIENCE, CERTIFICATIONS, STACK & AKSARA LAB =====
            <section id="about" class="band-light section-padded">
                <div class="container">
                    <div class="section-head reveal-on-scroll">
                        <h2 class="title-light">{move || get_copy(lang.get()).section_about_title}</h2>
                    </div>

                    <div class="bento-top-grid">
                        <div class="editorial-card reveal-on-scroll">
                            <div class="cv-block">
                                <h3 class="block-heading">{move || get_copy(lang.get()).experience_label}</h3>
                                <ul class="plain-list">
                                    {experience
                                        .into_iter()
                                        .map(|item| view! { <li>{item}</li> })
                                        .collect_view()}
                                </ul>
                            </div>

                            <div class="cv-block">
                                <h3 class="block-heading">{move || get_copy(lang.get()).education_label}</h3>
                                <ul class="plain-list">
                                    {education
                                        .into_iter()
                                        .map(|item| view! { <li>{item}</li> })
                                        .collect_view()}
                                </ul>
                            </div>

                            <div class="cv-block">
                                <h3 class="block-heading">{move || get_copy(lang.get()).certs_label}</h3>
                                <ul class="cert-list">
                                    {CERTIFICATIONS
                                        .iter()
                                        .map(|c| view! { <li class="cert-item">{*c}</li> })
                                        .collect_view()}
                                </ul>
                            </div>
                        </div>

                        <FilterableStackBento lang=lang skills=skills />
                    </div>

                    <AksaraByteLab lang=lang />
                </div>
            </section>

            // ===== ACT 3 (DARK INVERT): 3D SCULPTURE + REAL PROJECTS + AI PAVILION =====
            <section id="projects" class="band-dark section-padded">
                <div class="dark-3d-backdrop" aria-hidden="true">
                    <Real3DGeometryCanvas
                        reduced_motion=reduced_motion
                        pointer_x=pointer_x
                        pointer_y=pointer_y
                        scroll_progress=scroll_progress
                        dark_mode=true
                    />
                </div>

                <div class="container dark-content">
                    <div class="section-head reveal-on-scroll">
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
                            <h2 class="title-dark">{move || get_copy(lang.get()).section_ai_title}</h2>
                        </div>
                        <AiPavilion lang=lang />
                    </div>
                </div>
            </section>

            // ===== ACT 4 (LIGHT): GUESTBOOK & CONTACT =====
            <section id="contact" class="band-light section-padded">
                <div class="container">
                    <div class="section-head reveal-on-scroll">
                        <h2 class="title-light">{move || get_copy(lang.get()).section_contact_title}</h2>
                    </div>
                    <ContactShore lang=lang />
                </div>
            </section>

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
