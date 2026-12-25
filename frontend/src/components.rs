use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use crate::api::{
    has_supabase_config, post_chat, post_pantun, public_asset_url, submit_contact,
    submit_guestbook, ApiError, ChatTurn, PantunResponse,
};
use crate::data::{Project, Skill};
use crate::i18n::{get_copy, Lang, AKSARA_LAMPUNG};

/// Cyber-Tapis + PCB Circuit backdrop & Aksara Lampung terminal rain.
/// Animates strictly `transform` and `opacity`; falls back to static when `reduced_motion` is true.
#[component]
pub fn TapisBackdrop(reduced_motion: ReadSignal<bool>) -> impl IntoView {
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
            <div class="circuit-glow-layer"></div>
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

/// Vertical Way (river) & data-bus scroll progress indicator (transform: scaleY only).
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
            <span class="way-node node-1"></span>
            <span class="way-node node-2"></span>
            <span class="way-node node-3"></span>
        </aside>
    }
}

/// Interactive Engineer Terminal right in the Hero (real IT presence!).
#[component]
pub fn InteractiveTerminal(
    lang: ReadSignal<Lang>,
    owner_name: String,
    skills: ReadSignal<Vec<Skill>>,
    projects: ReadSignal<Vec<Project>>,
) -> impl IntoView {
    let initial_lines = vec![
        ("$ boot --target wasm32-unknown-unknown".to_string(), "cmd"),
        ("✓ leptos CSR mounted · theme=cyber-tapis · way_stream=online".to_string(), "ok"),
        ("$ echo \"Tabik Pun! Ketik perintah atau klik chip di bawah.\"".to_string(), "cmd"),
        ("Tabik Pun! Ketik perintah atau klik chip di bawah.".to_string(), "out"),
    ];

    let (lines, set_lines) = signal::<Vec<(String, &'static str)>>(initial_lines);
    let (cmd_input, set_cmd_input) = signal(String::new());
    let owner_stored = StoredValue::new(owner_name);

    let run_cmd = move |raw: String| {
        let cmd = raw.trim().to_lowercase();
        if cmd.is_empty() {
            return;
        }
        if cmd == "clear" {
            set_lines.set(vec![("✓ terminal buffer cleared".to_string(), "ok")]);
            return;
        }

        let response: Vec<(String, &'static str)> = match cmd.as_str() {
            "whoami" => vec![
                (format!("user   : {}", owner_stored.get_value()), "out"),
                ("role   : Informatics Engineering · Full-Stack & WASM".to_string(), "out"),
                ("origin : Lampung, Indonesia (Way Sekampung // Tapis)".to_string(), "accent"),
            ],
            "stack" | "cat stack.toml" => {
                let list = skills
                    .get()
                    .into_iter()
                    .map(|s| s.name)
                    .collect::<Vec<_>>()
                    .join(" · ");
                vec![
                    ("[dependencies]".to_string(), "accent"),
                    (format!("skills = [\"{list}\"]"), "out"),
                    ("runtime = \"Rust/Leptos WASM + Vercel Functions + Supabase\"".to_string(), "ok"),
                ]
            }
            "projects" | "ls projects/" => {
                let mut out = vec![("drwxr-xr-x  production/".to_string(), "accent")];
                for p in projects.get() {
                    let yr = p.year.map(|y| y.to_string()).unwrap_or_else(|| "2026".into());
                    out.push((format!("  -> {} [{}] ({})", p.title, yr, p.tags.join(", ")), "out"));
                }
                out
            }
            "aksara" => vec![
                ("Had Lampung (needs_review): ꤰ(ka) ꤱ(ga) ꤲ(nga) ꤳ(pa) ꤴ(ba) ꤵ(ma)".to_string(), "accent"),
                ("UTF-8 range: U+A930..U+A95F · scroll ke Lab Aksara untuk konversi biner!".to_string(), "ok"),
            ],
            "help" => vec![
                ("Perintah tersedia: whoami | stack | projects | aksara | clear".to_string(), "ok"),
            ],
            _ => vec![
                (format!("zsh: command not found: {cmd} (coba: whoami, stack, projects, aksara)"), "err"),
            ],
        };

        set_lines.update(|buf| {
            buf.push((format!("$ {cmd}"), "cmd"));
            buf.extend(response);
            if buf.len() > 14 {
                let drain_count = buf.len() - 14;
                buf.drain(0..drain_count);
            }
        });
    };

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let val = cmd_input.get();
        set_cmd_input.set(String::new());
        run_cmd(val);
    };

    view! {
        <div class="terminal-window" role="region" aria-label="Interactive developer terminal">
            <div class="terminal-chrome">
                <div class="chrome-dots" aria-hidden="true">
                    <span class="dot dot-red"></span>
                    <span class="dot dot-gold"></span>
                    <span class="dot dot-green"></span>
                </div>
                <span class="terminal-title">{move || get_copy(lang.get()).terminal_title}</span>
                <span class="wasm-badge">"WASM32"</span>
            </div>

            <div class="terminal-body">
                <For
                    each=move || lines.get().into_iter().enumerate()
                    key=|(i, _)| *i
                    children=move |(_, (text, kind))| {
                        let cls = match kind {
                            "cmd" => "term-line term-cmd",
                            "ok" => "term-line term-ok",
                            "accent" => "term-line term-accent",
                            "err" => "term-line term-err",
                            _ => "term-line term-out",
                        };
                        view! { <div class=cls>{text}</div> }
                    }
                />
            </div>

            <div class="terminal-presets">
                {["whoami", "stack", "projects", "aksara", "clear"]
                    .into_iter()
                    .map(|preset| {
                        view! {
                            <button
                                type="button"
                                class="term-chip"
                                on:click=move |_| run_cmd(preset.to_string())
                            >
                                {preset}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            <form class="terminal-input-row" on:submit=on_submit>
                <span class="term-prompt" aria-hidden="true">"❯"</span>
                <label class="sr-only" for="hero-term-input">
                    {move || get_copy(lang.get()).terminal_hint}
                </label>
                <input
                    id="hero-term-input"
                    type="text"
                    autocomplete="off"
                    placeholder="whoami / stack / projects / aksara"
                    prop:value=move || cmd_input.get()
                    on:input=move |ev| set_cmd_input.set(event_target_value(&ev))
                />
                <button type="submit" class="term-run-btn">"RUN"</button>
            </form>
        </div>
    }
}

/// Interactive 3D Siger + PCB Circuit Loom Medallion with live angle telemetry.
#[component]
pub fn SigerMedallion3D(
    lang: ReadSignal<Lang>,
    reduced_motion: ReadSignal<bool>,
) -> impl IntoView {
    let (tilt_x, set_tilt_x) = signal(0.0_f64);
    let (tilt_y, set_tilt_y) = signal(0.0_f64);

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
                    set_tilt_y.set((nx * 16.0).clamp(-16.0, 16.0));
                    set_tilt_x.set((-ny * 16.0).clamp(-16.0, 16.0));
                }
            }
        }
    };

    let on_leave = move |_| {
        set_tilt_x.set(0.0);
        set_tilt_y.set(0.0);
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
            on:mousemove=on_move
            on:mouseleave=on_leave
        >
            <div class="medallion-stage" style=stage_style>
                <div class="medallion-ring ring-cyan" aria-hidden="true"></div>
                <div class="medallion-ring ring-gold" aria-hidden="true"></div>
                <div class="medallion-ring ring-crimson" aria-hidden="true"></div>

                <div class="medallion-core">
                    <svg
                        class="siger-svg"
                        viewBox="0 0 260 175"
                        role="img"
                        aria-label="Siger Lampung emas berpadu jalur sirkuit PCB cyan dan motif Kain Tapis merah"
                    >
                        <defs>
                            <linearGradient id="sigerGold" x1="0%" y1="0%" x2="100%" y2="100%">
                                <stop offset="0%" stop-color="#FFE699" />
                                <stop offset="50%" stop-color="#F5C451" />
                                <stop offset="100%" stop-color="#B8821E" />
                            </linearGradient>
                            <linearGradient id="tapisCrimson" x1="0%" y1="0%" x2="100%" y2="0%">
                                <stop offset="0%" stop-color="#E63946" />
                                <stop offset="50%" stop-color="#9E1F28" />
                                <stop offset="100%" stop-color="#E63946" />
                            </linearGradient>
                            <linearGradient id="wayCyan" x1="0%" y1="0%" x2="100%" y2="0%">
                                <stop offset="0%" stop-color="#22D3EE" />
                                <stop offset="50%" stop-color="#A78BFA" />
                                <stop offset="100%" stop-color="#10B981" />
                            </linearGradient>
                        </defs>

                        // PCB circuit traces behind the Siger
                        <g stroke="#22D3EE" stroke-width="1.3" fill="none" opacity="0.72">
                            <path d="M16 42 H46 L60 56" />
                            <circle cx="16" cy="42" r="3" fill="#22D3EE" />
                            <path d="M244 42 H214 L200 56" />
                            <circle cx="244" cy="42" r="3" fill="#10B981" />
                            <path d="M24 140 H64 L78 126" />
                            <circle cx="24" cy="140" r="3" fill="#A78BFA" />
                            <path d="M236 140 H196 L182 126" />
                            <circle cx="236" cy="140" r="3" fill="#22D3EE" />
                        </g>

                        // Ceremonial crimson Tapis band
                        <path
                            d="M36 118 Q130 144 224 118 L212 135 Q130 156 48 135 Z"
                            fill="url(#tapisCrimson)"
                            stroke="#F5C451"
                            stroke-width="1.6"
                        />

                        // Nine-peak Lampung Siger crown
                        <path
                            d="M36 116 L45 72 L65 90 L82 48 L102 82 L130 22 L158 82 L178 48 L195 90 L215 72 L224 116 Q130 134 36 116 Z"
                            fill="url(#sigerGold)"
                            stroke="#FFF7D6"
                            stroke-width="1.5"
                        />

                        // Cyber-Tapis core microchip diamond inside Siger
                        <polygon points="130,62 144,82 130,102 116,82" fill="#07090F" stroke="#22D3EE" stroke-width="1.6" />
                        <polygon points="130,71 137,82 130,93 123,82" fill="#E63946" />
                        <circle cx="130" cy="82" r="2.6" fill="#22D3EE" />
                        <circle cx="88" cy="96" r="4.5" fill="#07090F" stroke="#22D3EE" stroke-width="1.4" />
                        <circle cx="172" cy="96" r="4.5" fill="#07090F" stroke="#10B981" stroke-width="1.4" />

                        // Flowing Way (river) cyber wave
                        <path
                            d="M24 156 Q77 142 130 156 T236 156"
                            fill="none"
                            stroke="url(#wayCyan)"
                            stroke-width="2.2"
                            stroke-linecap="round"
                        />
                    </svg>

                    <div class="telemetry-strip">
                        <span>{move || format!("RX:{:+.1}°", tilt_x.get())}</span>
                        <span class="sep">"|"</span>
                        <span>{move || format!("RY:{:+.1}°", tilt_y.get())}</span>
                        <span class="sep">"|"</span>
                        <span class="ok-dot">"● 60FPS"</span>
                    </div>
                    <p class="medallion-caption">{move || get_copy(lang.get()).medallion_caption}</p>
                </div>
            </div>
        </div>
    }
}

/// Interactive IT × Culture Lab: Aksara Lampung ↔ Unicode & UTF-8 Binary Transcoder.
#[component]
pub fn AksaraByteLab(lang: ReadSignal<Lang>) -> impl IntoView {
    let (selected, set_selected) = signal::<Vec<usize>>(vec![0, 1, 2]); // ka, ga, nga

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

    let combined_bin = move || {
        selected
            .get()
            .into_iter()
            .take(3)
            .map(|i| {
                let bits = AKSARA_LAMPUNG[i]
                    .glyph
                    .as_bytes()
                    .iter()
                    .map(|b| format!("{b:08b}"))
                    .collect::<Vec<_>>()
                    .join(" ");
                format!("{} ({}) => {}", AKSARA_LAMPUNG[i].glyph, AKSARA_LAMPUNG[i].codepoint, bits)
            })
            .collect::<Vec<_>>()
    };

    view! {
        <div class="lab-shell">
            <div class="lab-keypad">
                <div class="lab-bar">
                    <span class="lab-tag">"HAD LAMPUNG KEYPAD · needs_review"</span>
                    <button
                        type="button"
                        class="btn-mini"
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
            </div>

            <div class="lab-inspector">
                <div class="inspector-block">
                    <span class="insp-label">"AKSARA OUTPUT"</span>
                    <div class="insp-aksara">
                        {move || {
                            let s = combined_glyphs();
                            if s.is_empty() { "—".to_string() } else { s }
                        }}
                    </div>
                    <div class="insp-latin">
                        {move || {
                            let s = combined_latin();
                            if s.is_empty() { "Klik tombol aksara di kiri".to_string() } else { s }
                        }}
                    </div>
                </div>

                <div class="inspector-block">
                    <span class="insp-label">"UTF-8 HEX BUFFER"</span>
                    <code class="insp-hex">
                        {move || {
                            let h = combined_hex();
                            if h.is_empty() { "00 00 00".to_string() } else { h }
                        }}
                    </code>
                </div>

                <div class="inspector-block">
                    <span class="insp-label">"BINARY STREAM (3 GLYPH PERTAMA)"</span>
                    <div class="insp-bin-list">
                        <For
                            each=combined_bin
                            key=|line| line.clone()
                            children=move |line| view! { <code class="insp-bin">{line}</code> }
                        />
                    </div>
                </div>
            </div>
        </div>
    }
}

/// 3D tilt-enabled engineering deployment project card.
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

    let img_url = project.image_path.as_deref().and_then(public_asset_url);
    let title_alt = format!("Pratinjau proyek {}", project.title);
    let slug = project.id.clone();

    view! {
        <article
            class="project-card"
            style=card_style
            on:mousemove=on_move
            on:mouseleave=on_leave
        >
            <div class="project-topbar">
                <span class="repo-slug">{format!("repo://{slug}")}</span>
                <div class="project-badges">
                    {project.year.map(|y| view! { <span class="project-year">{y}</span> })}
                    {if project.needs_review {
                        view! {
                            <span class="review-pill" title="needs_review">
                                {move || get_copy(lang.get()).project_needs_review}
                            </span>
                        }
                        .into_any()
                    } else {
                        view! { <span class="live-pill">"● SHIPPED"</span> }.into_any()
                    }}
                </div>
            </div>

            {img_url.map(|src| {
                view! {
                    <div class="project-media">
                        <img src=src alt=title_alt loading="lazy" decoding="async" />
                    </div>
                }
            })}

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

/// Dual-theme AI Console (Cyan/Slate for /api/chat, Crimson/Gold for /api/pantun).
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
            <div class="panel-cyber chat-panel">
                <div class="panel-header">
                    <h3>{move || get_copy(lang.get()).chat_title}</h3>
                    <span class="cyan-pill">{move || lang.get().code().to_uppercase()}</span>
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
                                        <span class="bubble-role">{if is_user { "USER" } else { "ASSISTANT" }}</span>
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
                        class="btn-cyan"
                        disabled=move || chat_loading.get() || chat_input.get().trim().is_empty()
                    >
                        {move || get_copy(lang.get()).chat_send}
                    </button>
                </form>
            </div>

            <div class="panel-tapis pantun-panel">
                <div class="panel-header">
                    <h3>{move || get_copy(lang.get()).pantun_title}</h3>
                    <span class="review-pill">"needs_review"</span>
                </div>
                <p class="panel-notice">{move || get_copy(lang.get()).pantun_subtitle}</p>

                <div class="chip-row">
                    {["Kopi Lampung", "Rust WASM", "Aliran Way"]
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

/// Guestbook & Direct Contact section.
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
                <form class="panel-tapis form-stack" on:submit=on_guestbook>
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

                <form class="panel-cyber form-stack" on:submit=on_contact>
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
                    <button type="submit" class="btn-cyan" disabled=move || !configured || ct_busy.get()>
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
