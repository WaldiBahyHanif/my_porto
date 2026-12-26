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
    ProjectShowcaseRow, ScrollDrivenMotionBands, StickyScrollHero,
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
    let (hero_scroll, set_hero_scroll) = signal(0.0_f64);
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
            // Hero sticky stage is 165vh -> 65vh of active scrub travel
            let hero_travel = (win_h * 0.65).max(1.0);
            set_hero_scroll.set((scroll_y / hero_travel).clamp(0.0, 1.0));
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

            // ===== ACT 1 (DARK CINEMATIC): STICKY SCROLL-SCRUBBED 3D HERO =====
            <StickyScrollHero
                lang=lang
                hero_scroll=hero_scroll
                pointer_x=pointer_x
                pointer_y=pointer_y
                reduced_motion=reduced_motion
            />

            // COUNTER-SCROLLING KINETIC MOTION GRAPHICS BANDS
            <ScrollDrivenMotionBands
                scroll_progress=scroll_progress
                reduced_motion=reduced_motion
            />

            // ===== ACT 2 (LIGHT STRUCTURED 12-COL BENTO): PORTRAIT, STATS, TIMELINE, CERTS, STACK & LAB =====
            <section id="about" class="band-light section-padded">
                <div class="container">
                    <div class="section-head reveal-on-scroll">
                        <h2 class="title-light">{move || get_copy(lang.get()).section_about_title}</h2>
                    </div>

                    <div class="bento-12">
                        // Tile A: Waldi Portrait (4 cols)
                        <div class="bento-tile span-4 portrait-tile reveal-on-scroll">
                            <img
                                src="/images/waldi.jpg"
                                alt="Foto studio Waldi Bahy Hanif Ramadhani"
                                class="bento-portrait"
                                decoding="async"
                            />
                            <div class="portrait-meta">
                                <strong>"Waldi Bahy Hanif Ramadhani"</strong>
                                <span>"Yogyakarta · Lampung"</span>
                            </div>
                        </div>

                        // Tile B: Bio + 4 Structured Metric Blocks (8 cols)
                        <div class="bento-tile span-8 reveal-on-scroll">
                            <p class="bento-bio-lead">{move || get_copy(lang.get()).hero_subtitle}</p>
                            <div class="stats-row">
                                <div class="stat-box">
                                    <strong>"UTY '24"</strong>
                                    <span>"S1 Informatika"</span>
                                </div>
                                <div class="stat-box">
                                    <strong>"Asah 2026"</strong>
                                    <span>"Dicoding × GoTo"</span>
                                </div>
                                <div class="stat-box">
                                    <strong>"5+"</strong>
                                    <span>"Sertifikasi"</span>
                                </div>
                                <div class="stat-box">
                                    <strong>"15+"</strong>
                                    <span>"Tech Stack"</span>
                                </div>
                            </div>
                            <div class="social-row">
                                <a href="https://github.com/WaldiBahyHanif" target="_blank" rel="noopener noreferrer" class="btn-ink-solid">"GitHub ↗"</a>
                                <a href="https://www.linkedin.com/in/waldi-bahy" target="_blank" rel="noopener noreferrer" class="btn-outline">"LinkedIn ↗"</a>
                                <a href="mailto:waldibahyhaniframadhani@gmail.com" class="btn-outline">"Email ↗"</a>
                            </div>
                        </div>

                        // Tile C: Experience & Education Timeline (7 cols)
                        <div class="bento-tile span-7 reveal-on-scroll">
                            <h3>{move || get_copy(lang.get()).experience_label}</h3>
                            <ul class="timeline-list">
                                {experience
                                    .into_iter()
                                    .map(|item| view! { <li>{item}</li> })
                                    .collect_view()}
                            </ul>
                            <h3 class="mt-gap">{move || get_copy(lang.get()).education_label}</h3>
                            <ul class="timeline-list">
                                {education
                                    .into_iter()
                                    .map(|item| view! { <li>{item}</li> })
                                    .collect_view()}
                            </ul>
                        </div>

                        // Tile D: 5 Dicoding Certifications (5 cols)
                        <div class="bento-tile span-5 reveal-on-scroll">
                            <h3>{move || get_copy(lang.get()).certs_label}</h3>
                            <ol class="cert-list">
                                {CERTIFICATIONS
                                    .iter()
                                    .enumerate()
                                    .map(|(i, c)| {
                                        view! {
                                            <li class="cert-item">
                                                <span class="cert-num">{format!("{:02}", i + 1)}</span>
                                                <span>{*c}</span>
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ol>
                        </div>

                        // Tile E: Filterable Tech Stack (5 cols) + Tile F: Aksara Lab (7 cols)
                        <FilterableStackBento lang=lang skills=skills />
                        <AksaraByteLab lang=lang />
                    </div>
                </div>
            </section>

            // ===== ACT 3 (DARK STUDIO): STRUCTURED CASE-STUDY PROJECTS & AI PAVILION =====
            <section id="projects" class="band-dark section-padded">
                <div class="container">
                    <div class="section-head reveal-on-scroll">
                        <h2 class="title-dark">{move || get_copy(lang.get()).section_projects_title}</h2>
                    </div>

                    <div class="projects-stack">
                        <For
                            each=move || projects.get().into_iter().enumerate()
                            key=|(_, p)| p.id.clone()
                            children=move |(idx, project)| {
                                view! { <ProjectShowcaseRow index=idx project=project lang=lang /> }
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
