use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use crate::api::{
    has_supabase_config, post_chat, post_pantun, public_asset_url, submit_contact,
    submit_guestbook, ApiError, ChatTurn, PantunResponse,
};
use crate::data::Project;
use crate::i18n::{get_copy, Lang, AKSARA_LAMPUNG};

/// Background Kain Tapis geometric motif + Aksara Lampung terminal rain.
/// Animates strictly `transform` and `opacity`; falls back to static when `reduced_motion` is true.
#[component]
pub fn TapisBackdrop(reduced_motion: ReadSignal<bool>) -> impl IntoView {
    // 6 columns on desktop; CSS hides columns 3..6 on mobile (<768px) to keep 60fps.
    let streams: [(usize, &'static str); 6] = [
        (0, "stream-col col-1"),
        (3, "stream-col col-2"),
        (6, "stream-col col-3 mobile-hide"),
        (9, "stream-col col-4 mobile-hide"),
        (12, "stream-col col-5 mobile-hide"),
        (15, "stream-col col-6 mobile-hide"),
    ];

    view! {
        <div class="tapis-backdrop" aria-hidden="true">
            <div class="tapis-weave-layer"></div>
            <div class="tapis-vignette"></div>
            <Show when=move || !reduced_motion.get()>
                <div class="aksara-rain">
                    {streams
                        .into_iter()
                        .map(|(offset, cls)| {
                            let glyphs: Vec<&'static str> = (0..7)
                                .map(|i| AKSARA_LAMPUNG[(offset + i) % AKSARA_LAMPUNG.len()].glyph)
                                .collect();
                            view! {
                                <div class=cls>
                                    {glyphs
                                        .into_iter()
                                        .map(|g| view! { <span class="aksara-char">{g}</span> })
                                        .collect_view()}
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </Show>
        </div>
    }
}

/// Vertical river-flow ("Way") scroll progress spine using transform: scaleY only.
#[component]
pub fn WayRiverSpine(progress: ReadSignal<f64>) -> impl IntoView {
    view! {
        <aside class="way-spine" aria-hidden="true">
            <div class="way-track">
                <div
                    class="way-current"
                    style=move || format!("transform: scaleY({:.4});", progress.get().clamp(0.02, 1.0))
                ></div>
            </div>
            <span class="way-dot way-dot-top"></span>
            <span class="way-dot way-dot-mid"></span>
            <span class="way-dot way-dot-bot"></span>
        </aside>
    }
}

/// Interactive 3D Siger & Kain Tapis Medallion (CSS preserve-3d + pointer tilt).
/// Respects reduced_motion and automatically stays flat on coarse-pointer mobile.
#[component]
pub fn SigerMedallion3D(
    lang: ReadSignal<Lang>,
    reduced_motion: ReadSignal<bool>,
) -> impl IntoView {
    let (tilt_x, set_tilt_x) = signal(0.0_f64);
    let (tilt_y, set_tilt_y) = signal(0.0_f64);
    let (active, set_active) = signal(false);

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
                    set_tilt_y.set((nx * 14.0).clamp(-14.0, 14.0));
                    set_tilt_x.set((-ny * 14.0).clamp(-14.0, 14.0));
                    set_active.set(true);
                }
            }
        }
    };

    let on_leave = move |_| {
        set_tilt_x.set(0.0);
        set_tilt_y.set(0.0);
        set_active.set(false);
    };

    let stage_style = move || {
        if reduced_motion.get() {
            "transform: none;".to_string()
        } else {
            format!(
                "transform: perspective(1000px) rotateX({:.2}deg) rotateY({:.2}deg);",
                tilt_x.get(),
                tilt_y.get()
            )
        }
    };

    view! {
        <div
            class="medallion-shell"
            class:is-tilting=move || active.get()
            on:mousemove=on_move
            on:mouseleave=on_leave
        >
            <div class="medallion-stage" style=stage_style>
                <div class="medallion-ring ring-outer" aria-hidden="true"></div>
                <div class="medallion-ring ring-inner" aria-hidden="true"></div>

                <div class="medallion-core">
                    <svg
                        class="siger-svg"
                        viewBox="0 0 240 160"
                        role="img"
                        aria-label="Ilustrasi Siger Lampung emas di atas motif Kain Tapis"
                    >
                        <defs>
                            <linearGradient id="sigerGold" x1="0%" y1="0%" x2="100%" y2="100%">
                                <stop offset="0%" stop-color="#F6DA8E" />
                                <stop offset="50%" stop-color="#D8A84E" />
                                <stop offset="100%" stop-color="#8C6220" />
                            </linearGradient>
                            <linearGradient id="tapisCrimson" x1="0%" y1="0%" x2="0%" y2="100%">
                                <stop offset="0%" stop-color="#B92630" />
                                <stop offset="100%" stop-color="#6B1018" />
                            </linearGradient>
                        </defs>
                        // Base ceremonial crimson band
                        <path
                            d="M28 118 Q120 144 212 118 L200 136 Q120 156 40 136 Z"
                            fill="url(#tapisCrimson)"
                            stroke="#F2CE7E"
                            stroke-width="1.5"
                        />
                        // Nine-peak Lampung Siger silhouette
                        <path
                            d="M28 116 L36 74 L56 92 L72 52 L92 84 L120 26 L148 84 L168 52 L184 92 L204 74 L212 116 Q120 134 28 116 Z"
                            fill="url(#sigerGold)"
                            stroke="#FFF2CC"
                            stroke-width="1.4"
                        />
                        // Geometric Tapis diamond embroidery inside Siger
                        <polygon points="120,64 132,82 120,100 108,82" fill="#0B0708" stroke="#F2CE7E" stroke-width="1.4" />
                        <polygon points="120,72 126,82 120,92 114,82" fill="#9E1F28" />
                        <circle cx="80" cy="96" r="4.5" fill="#0B0708" stroke="#F2CE7E" stroke-width="1.2" />
                        <circle cx="160" cy="96" r="4.5" fill="#0B0708" stroke="#F2CE7E" stroke-width="1.2" />
                        // Flowing Way (river) wave beneath
                        <path
                            d="M20 148 Q70 138 120 148 T220 148"
                            fill="none"
                            stroke="#D8A84E"
                            stroke-width="1.6"
                            stroke-linecap="round"
                            opacity="0.75"
                        />
                    </svg>
                    <div class="medallion-aksara" aria-label="Aksara Lampung Ka Ga Nga">
                        "ꤰ · ꤱ · ꤲ"
                    </div>
                    <p class="medallion-caption">{move || get_copy(lang.get()).medallion_caption}</p>
                </div>
            </div>
        </div>
    }
}

/// 3D tilt-enabled project card with fallback for mobile/reduced-motion.
#[component]
pub fn ProjectCard3D(
    project: Project,
    lang: ReadSignal<Lang>,
    reduced_motion: ReadSignal<bool>,
) -> impl IntoView {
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
                    set_ry.set((nx * 6.0).clamp(-6.0, 6.0));
                    set_rx.set((-ny * 6.0).clamp(-6.0, 6.0));
                }
            }
        }
    };

    let on_leave = move |_| {
        set_rx.set(0.0);
        set_ry.set(0.0);
    };

    let card_style = move || {
        if reduced_motion.get() {
            "transform: none;".to_string()
        } else {
            format!(
                "transform: perspective(900px) rotateX({:.2}deg) rotateY({:.2}deg);",
                rx.get(),
                ry.get()
            )
        }
    };

    let img_url = project
        .image_path
        .as_deref()
        .and_then(public_asset_url);
    let title_alt = format!("Pratinjau proyek {}", project.title);

    view! {
        <article
            class="project-card"
            style=card_style
            on:mousemove=on_move
            on:mouseleave=on_leave
        >
            <div class="project-card-border" aria-hidden="true"></div>
            {img_url.map(|src| {
                view! {
                    <div class="project-media">
                        <img src=src alt=title_alt loading="lazy" decoding="async" />
                    </div>
                }
            })}
            <div class="project-meta">
                {project.year.map(|y| view! { <span class="project-year">{y}</span> })}
                {project.needs_review.then(|| {
                    view! {
                        <span class="review-pill" title="needs_review">
                            {move || get_copy(lang.get()).project_needs_review}
                        </span>
                    }
                })}
            </div>
            <h3 class="project-title">{project.title}</h3>
            <p class="project-summary">{project.summary}</p>
            <ul class="tag-list" aria-label="Teknologi proyek">
                {project
                    .tags
                    .into_iter()
                    .map(|tag| view! { <li class="tag-chip">{tag}</li> })
                    .collect_view()}
            </ul>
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

/// Interactive "Tanya Saya" (/api/chat) + Lampung Pantun (/api/pantun) Pavilion.
#[component]
pub fn AiPavilion(lang: ReadSignal<Lang>) -> impl IntoView {
    // Chat state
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

    // Pantun state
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
            // Chat panel
            <div class="loom-panel chat-panel">
                <div class="panel-header">
                    <h3>{move || get_copy(lang.get()).chat_title}</h3>
                    <span class="lang-tag">{move || lang.get().code().to_uppercase()}</span>
                </div>
                <p class="panel-notice">{move || get_copy(lang.get()).chat_notice}</p>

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
                                        <span class="bubble-role">{if is_user { "Anda" } else { "Asisten" }}</span>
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
                        class="btn-primary"
                        disabled=move || chat_loading.get() || chat_input.get().trim().is_empty()
                    >
                        {move || get_copy(lang.get()).chat_send}
                    </button>
                </form>
            </div>

            // Pantun Lampung easter egg panel
            <div class="loom-panel pantun-panel">
                <div class="panel-header">
                    <h3>{move || get_copy(lang.get()).pantun_title}</h3>
                    <span class="review-pill">"needs_review"</span>
                </div>
                <p class="panel-notice">{move || get_copy(lang.get()).pantun_subtitle}</p>

                <div class="chip-row">
                    {["Kopi Lampung", "Kode Rust", "Aliran Way"]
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

/// Guestbook & Direct Contact section (Supabase anon insert, Prefer: return=minimal).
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
                    <p class="panel-notice config-banner">
                        {move || get_copy(lang.get()).supabase_unconfigured}
                    </p>
                }
            })}
            <div class="contact-grid">
                <form class="loom-panel form-stack" on:submit=on_guestbook>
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

                <form class="loom-panel form-stack" on:submit=on_contact>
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
                    <label for="ct-msg">{move || get_copy(lang.get()).guestbook_message}</label>
                    <textarea
                        id="ct-msg"
                        rows="3"
                        maxlength="5000"
                        required
                        prop:value=move || ct_msg.get()
                        on:input=move |ev| set_ct_msg.set(event_target_value(&ev))
                        disabled=!configured
                    ></textarea>
                    <button type="submit" class="btn-primary" disabled=move || !configured || ct_busy.get()>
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
