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
    AiPavilion, AksaraByteLab, ContactShore, InteractiveTerminal, ProjectCard3D, SigerMedallion3D,
    TapisBackdrop, WayRiverSpine,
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
    let (scroll_progress, set_scroll_progress) = signal(0.05_f64);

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

    Effect::new(move |_| {
        if let Some(window) = web_sys::window() {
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
                let ratio = (scroll_y / max_scroll).clamp(0.02, 1.0);
                set_scroll_progress.set(ratio);
            });
            let _ = window.add_event_listener_with_callback("scroll", cb.as_ref().unchecked_ref());
            cb.forget();
        }
    });

    let education = cv_profile.education.clone();
    let experience = cv_profile.experience.clone();
    let contact_items = cv_profile.contact.clone();
    let owner_name = cv_profile.name.clone();
    let owner_bio = cv_profile.bio.clone();

    view! {
        <div
            class="app-shell"
            class:reduced-motion=move || reduced_motion.get()
        >
            <TapisBackdrop reduced_motion=reduced_motion />
            <WayRiverSpine progress=scroll_progress />

            <header class="top-bar">
                <a href="#top" class="brand-mark">
                    <span class="brand-glyph" aria-hidden="true">"ꤰ"</span>
                    <span class="brand-text">"MY_PORTO"</span>
                    <span class="brand-status">"● ONLINE"</span>
                </a>

                <nav class="nav-links" aria-label="Navigasi utama">
                    <a href="#lab">{move || get_copy(lang.get()).nav_lab}</a>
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
            </header>

            <main id="top" class="river-main">
                // HERO — CYBER-TAPIS COMMAND DECK
                <section class="hero-section">
                    <div class="hero-copy">
                        <div class="status-ticker">
                            <span class="ticker-dot"></span>
                            <span>{move || get_copy(lang.get()).hero_eyebrow}</span>
                            <span class="way-depth">
                                {move || format!("WAY {:.0}%", scroll_progress.get() * 100.0)}
                            </span>
                        </div>

                        <h1 class="hero-title">
                            {move || get_copy(lang.get()).hero_title_prefix}
                            <span class="hero-accent">
                                " " {move || get_copy(lang.get()).hero_title_accent}
                            </span>
                        </h1>
                        <p class="hero-subtitle">{move || get_copy(lang.get()).hero_subtitle}</p>

                        <Show when=move || lang.get().needs_cultural_review()>
                            <p class="review-banner">
                                {move || get_copy(lang.get()).cultural_review_badge}
                            </p>
                        </Show>

                        <div class="hero-actions">
                            <a href="#projects" class="btn-crimson">
                                {move || get_copy(lang.get()).hero_cta_projects}
                            </a>
                            <a href="#assistant" class="btn-cyan-outline">
                                {move || get_copy(lang.get()).hero_cta_chat}
                            </a>
                        </div>

                        <InteractiveTerminal
                            lang=lang
                            owner_name=owner_name.clone()
                            skills=skills
                            projects=projects
                        />
                    </div>

                    <SigerMedallion3D lang=lang reduced_motion=reduced_motion />
                </section>

                // 01 — AKSARA × UTF-8 BYTE LAB
                <section id="lab" class="river-section">
                    <div class="section-head">
                        <p class="eyebrow eyebrow-cyan">{move || get_copy(lang.get()).lab_kicker}</p>
                        <h2>{move || get_copy(lang.get()).lab_title}</h2>
                        <p class="section-lead">{move || get_copy(lang.get()).lab_desc}</p>
                    </div>
                    <AksaraByteLab lang=lang />
                </section>

                // 02 — ARCHITECTURE & SKILLS
                <section id="about" class="river-section">
                    <div class="section-head">
                        <p class="eyebrow eyebrow-gold">{move || get_copy(lang.get()).section_about_kicker}</p>
                        <h2>{move || get_copy(lang.get()).section_about_title}</h2>
                    </div>

                    <div class="about-grid">
                        <div class="panel-tapis profile-card">
                            <div class="ide-tab">"profile.md"</div>
                            <h3 class="owner-name">{owner_name}</h3>
                            <p class="owner-bio">{owner_bio}</p>

                            <div class="cv-columns">
                                <div>
                                    <h4 class="sub-label">{move || get_copy(lang.get()).education_label}</h4>
                                    <ul class="plain-list">
                                        {education
                                            .into_iter()
                                            .map(|item| view! { <li>{item}</li> })
                                            .collect_view()}
                                    </ul>
                                </div>
                                <div>
                                    <h4 class="sub-label">{move || get_copy(lang.get()).experience_label}</h4>
                                    <ul class="plain-list">
                                        {experience
                                            .into_iter()
                                            .map(|item| view! { <li>{item}</li> })
                                            .collect_view()}
                                    </ul>
                                </div>
                            </div>

                            {(!contact_items.is_empty()).then(|| {
                                view! {
                                    <ul class="contact-inline">
                                        {contact_items
                                            .into_iter()
                                            .map(|c| view! { <li>{c}</li> })
                                            .collect_view()}
                                    </ul>
                                }
                            })}
                        </div>

                        <div class="panel-cyber skills-card">
                            <div class="panel-header">
                                <h3>{move || get_copy(lang.get()).skills_label}</h3>
                                <span class="live-pill">
                                    {move || {
                                        if from_supabase.get() {
                                            get_copy(lang.get()).data_source_supabase
                                        } else {
                                            get_copy(lang.get()).data_source_local
                                        }
                                    }}
                                </span>
                            </div>
                            <ul class="skill-grid">
                                <For
                                    each=move || skills.get()
                                    key=|s| s.name.clone()
                                    children=move |skill| {
                                        view! {
                                            <li class="skill-item">
                                                <span class="skill-dot" aria-hidden="true"></span>
                                                <span class="skill-name">{skill.name}</span>
                                                {skill.level.map(|lvl| view! { <span class="skill-meta">{lvl}</span> })}
                                            </li>
                                        }
                                    }
                                />
                            </ul>
                        </div>
                    </div>
                </section>

                // 03 — PRODUCTION BUILDS (PROJECTS)
                <section id="projects" class="river-section">
                    <div class="section-head">
                        <p class="eyebrow eyebrow-crimson">{move || get_copy(lang.get()).section_projects_kicker}</p>
                        <h2>{move || get_copy(lang.get()).section_projects_title}</h2>
                    </div>

                    <div class="projects-grid">
                        <For
                            each=move || projects.get()
                            key=|p| p.id.clone()
                            children=move |project| {
                                view! {
                                    <ProjectCard3D
                                        project=project
                                        lang=lang
                                        reduced_motion=reduced_motion
                                    />
                                }
                            }
                        />
                    </div>
                </section>

                // 04 — AI CONSOLE & PANTUN LOOM
                <section id="assistant" class="river-section">
                    <div class="section-head">
                        <p class="eyebrow eyebrow-cyan">{move || get_copy(lang.get()).section_ai_kicker}</p>
                        <h2>{move || get_copy(lang.get()).section_ai_title}</h2>
                    </div>
                    <AiPavilion lang=lang />
                </section>

                // 05 — GUESTBOOK & CONTACT
                <section id="contact" class="river-section">
                    <div class="section-head">
                        <p class="eyebrow eyebrow-gold">{move || get_copy(lang.get()).section_contact_kicker}</p>
                        <h2>{move || get_copy(lang.get()).section_contact_title}</h2>
                    </div>
                    <ContactShore lang=lang />
                </section>
            </main>

            <footer class="site-footer">
                <p class="footer-motto">{move || get_copy(lang.get()).footer_motto}</p>
                <p class="footer-gloss">{move || get_copy(lang.get()).footer_motto_gloss}</p>
                <p class="footer-tech">"RUST · LEPTOS CSR · WASM32 · VERCEL · SUPABASE"</p>
            </footer>
        </div>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
