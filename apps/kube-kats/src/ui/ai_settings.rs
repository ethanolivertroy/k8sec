#[cfg(not(target_arch = "wasm32"))]
use crate::ai::{AiProvider, open_external_url};
use crate::paper::{PaperIconKind, cut_paper_icon, neatline_rule};
use crate::state::AppState;
use crate::theme::{PaperExt, WorkbenchTheme, italic_num, serif, small_caps};
#[cfg(not(target_arch = "wasm32"))]
use crate::ui::{paper_primary_btn, paper_secondary_btn, paper_stamp};
use crate::ui::LayoutCtx;
use rune::{El, ScrollSpec, col, el, row, text};
#[cfg(not(target_arch = "wasm32"))]
use rune_kit::TextInput;
use rune_kit::Kit;

/// The AI screen: on desktop, connect a provider for the built-in tutor; on
/// the web, choose which AI app questions open in.
pub fn view(s: &AppState, t: &WorkbenchTheme, k: &Kit, ly: LayoutCtx) -> El {
    #[cfg(target_arch = "wasm32")]
    let sheet = {
        let _ = k;
        handoff_sheet(s, t, ly)
    };
    #[cfg(not(target_arch = "wasm32"))]
    let sheet = byok_sheet(s, t, k, ly);

    #[allow(unused_mut)]
    let mut page = col()
        .w_full()
        .h_full()
        .pl(ly.page_px() + ly.safe_left())
        .pr(ly.page_px() + ly.safe_right())
        .pt(24.0)
        .pb(24.0 + ly.safe_bottom())
        .gap(20.0)
        .items_center()
        .scroll(ScrollSpec::default())
        .child(sheet);

    #[cfg(not(target_arch = "wasm32"))]
    {
        page = page.child(desktop_updates_card(s, t, ly));
    }

    page
}

/// Card header shared by both versions of the screen.
fn sheet_header(title: &str, note: &str, t: &WorkbenchTheme, compact: bool) -> El {
    row()
        .grow(1.0)
        .min_w(220.0)
        .gap(12.0)
        .items_start()
        .child(cut_paper_icon(
            PaperIconKind::Lantern,
            t.teal,
            t,
            if compact { 28.0 } else { 36.0 },
        ))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(4.0)
                .child(
                    text("AI STUDY COMPANION")
                        .font(small_caps(10.0))
                        .color(t.terracotta),
                )
                .child(
                    text(title.to_string())
                        .font(serif(if compact { 20.0 } else { 24.0 }, 700.0).tracking(-0.3))
                        .color(t.ink)
                        .w_full()
                        .wrap(),
                )
                .child(
                    text(note.to_string())
                        .font(serif(13.0, 400.0).lh(19.0))
                        .color(t.ink_muted)
                        .w_full()
                        .wrap(),
                ),
        )
}

/// Chips for picking the AI app questions open in (web build).
#[cfg(target_arch = "wasm32")]
pub fn handoff_app_picker(s: &AppState, t: &WorkbenchTheme) -> El {
    use crate::ai::HandoffApp;
    let mut chips = row().w_full().gap(8.0).flex_wrap();
    for &app in HandoffApp::ALL {
        let active = s.ai_config.handoff_app == app;
        chips = chips.child(
            el().key(format!("handoff-{}", app.label()))
                .padding(8.0)
                .px(14.0)
                .radius(4.0)
                .fill(if active { t.teal_tint } else { t.card })
                .hover_fill(if active { t.teal_tint } else { t.card_hover })
                .border(1.0, if active { t.teal } else { t.ink_muted })
                .smooth_spring()
                .paper_tile_press()
                .on_press(move |s: &mut AppState| s.set_handoff_app(app))
                .child(
                    text(app.label())
                        .font(serif(14.0, if active { 700.0 } else { 500.0 }))
                        .color(if active { t.teal } else { t.ink }),
                ),
        );
    }
    chips
}

#[cfg(target_arch = "wasm32")]
fn handoff_sheet(s: &AppState, t: &WorkbenchTheme, ly: LayoutCtx) -> El {
    let compact = ly.is_compact();
    let app = s.ai_config.handoff_app;
    let how = if app.prefills() {
        format!(
            "Tapping ASK AI opens {} with the question, its options, and what you asked already typed in. Review it and press send.",
            app.label()
        )
    } else {
        format!(
            "{} links can't carry a prompt, so tapping ASK AI copies the question and opens {}. Paste it in and send.",
            app.label(),
            app.label()
        )
    };
    col()
        .w_full()
        .max_w(780.0)
        .padding(ly.card_pad())
        .gap(18.0)
        .paper_card(t)
        .child(sheet_header(
            "Ask Your AI App",
            "Questions open in the AI app you already use, signed in to your own account. On a phone it opens the app if you have it installed. Nothing goes through k8sec.dev.",
            t,
            compact,
        ))
        .child(neatline_rule(t))
        .child(
            col()
                .w_full()
                .gap(9.0)
                .child(text("OPEN QUESTIONS IN").font(small_caps(10.5)).color(t.ink_muted))
                .child(handoff_app_picker(s, t))
                .child(
                    text(how)
                        .font(serif(12.5, 400.0).lh(18.0))
                        .color(t.ink)
                        .w_full()
                        .wrap(),
                ),
        )
        .child(
            text("Want answers inside the field manual? The desktop app has a built-in tutor that uses your own OpenAI, Claude, Gemini, Grok, OpenCode, or Ollama account.")
                .font(italic_num(12.0, 400.0))
                .color(t.ink_muted)
                .w_full()
                .wrap(),
        )
}

/// Clickable chips for the provider's curated models; picking one fills the
/// model field (any other ID can still be typed by hand).
#[cfg(not(target_arch = "wasm32"))]
fn model_presets_row(s: &AppState, t: &WorkbenchTheme) -> El {
    let provider = s.ai_config.provider;
    let current = s.ai_model_edit.text.trim();
    let mut chips = row().w_full().gap(8.0).flex_wrap();
    for (i, &(id, name)) in provider.models().iter().enumerate() {
        let active = current == id;
        let label = if i == 0 {
            format!("{name} · default")
        } else {
            name.to_string()
        };
        chips = chips.child(
            el().key(format!("model-{id}"))
                .padding(7.0)
                .px(11.0)
                .radius(4.0)
                .fill(if active { t.teal_tint } else { t.card })
                .hover_fill(if active { t.teal_tint } else { t.card_hover })
                .border(1.0, if active { t.teal } else { t.ink_muted })
                .smooth_spring()
                .paper_tile_press()
                .on_press(move |s: &mut AppState| s.set_ai_model(id))
                .child(
                    text(label)
                        .font(italic_num(12.0, if active { 600.0 } else { 400.0 }))
                        .color(if active { t.teal } else { t.ink }),
                ),
        );
    }
    chips
}

#[cfg(not(target_arch = "wasm32"))]
fn byok_sheet(s: &AppState, t: &WorkbenchTheme, k: &Kit, ly: LayoutCtx) -> El {
    let compact = ly.is_compact();

    let mut providers_row = row().w_full().gap(10.0).flex_wrap();
    for &p in AiProvider::ALL {
        let active = s.ai_config.provider == p;
        providers_row = providers_row.child(
            el().key(format!("prov-{}", p.label()))
                .grow(1.0)
                .min_w(if compact { 140.0 } else { 150.0 })
                .padding(13.0)
                .paper_card_nested(t)
                .fill(if active { t.teal_tint } else { t.card })
                .hover_fill(if active { t.teal_tint } else { t.card_hover })
                .smooth_spring()
                .paper_tile_press()
                .on_press(move |s: &mut AppState| s.set_ai_provider(p))
                .child(
                    col()
                        .w_full()
                        .min_w(0.0)
                        .gap(3.0)
                        .child(
                            text(p.label())
                                .font(serif(14.0, 700.0))
                                .color(if active { t.teal } else { t.ink })
                                .w_full()
                                .wrap(),
                        )
                        .child(
                            text(p.default_model())
                                .font(italic_num(11.0, 400.0))
                                .color(t.ink_muted)
                                .w_full()
                                .wrap(),
                        ),
                ),
        );
    }

    let storage_note = "Use your own OpenAI, Anthropic Claude, Google Gemini, xAI Grok, or OpenCode account, or local Ollama. Keys are stored locally in ~/.config/kube-kats/state.json.";

    let provider = s.ai_config.provider;
    let key_url = provider.key_url();
    let key_button_label = match provider {
        AiProvider::OpenCode | AiProvider::OpenCodeGo => "SIGN IN TO OPENCODE ↗",
        AiProvider::Ollama => "GET OLLAMA ↗",
        _ => "GET A KEY ↗",
    };
    let opencode_hint = match provider {
        AiProvider::OpenCode => Some(
            "Sign in at opencode.ai/console, add credits, and copy your API key (oc_sk_…). Billed per request to your OpenCode account.",
        ),
        AiProvider::OpenCodeGo => Some(
            "Sign in at opencode.ai/console with an active Go plan and copy your API key. Usage counts against your Go plan's limits.",
        ),
        _ => None,
    };

    let env_hint = format!(
        "Or export {} in your shell — detected automatically on launch.",
        s.ai_config.provider.env_var_name()
    );

    let mut sheet = col()
        .w_full()
        .max_w(780.0)
        .padding(ly.card_pad())
        .gap(18.0)
        .paper_card(t)
        .child(
            row()
                .w_full()
                .gap(14.0)
                .justify_between()
                .items_start()
                .flex_wrap()
                .child(sheet_header("Connect Your AI Tutor", storage_note, t, compact))
                .child(paper_stamp(
                    if s.ai_config.is_ready() {
                        "CONNECTED"
                    } else {
                        "KEY NEEDED"
                    },
                    if s.ai_config.is_ready() {
                        t.sage
                    } else {
                        t.ochre_dark
                    },
                    if s.ai_config.is_ready() {
                        t.sage_tint
                    } else {
                        t.ochre_tint
                    },
                    t,
                )),
        )
        .child(neatline_rule(t))
        .child(
            col()
                .w_full()
                .gap(9.0)
                .child(
                    text("1. PROVIDER")
                        .font(small_caps(10.5))
                        .color(t.ink_muted),
                )
                .child(providers_row),
        )
        .child(
            col()
                .w_full()
                .gap(6.0)
                .child(text("2. MODEL").font(small_caps(10.5)).color(t.ink_muted))
                .child(
                    TextInput::new(&s.ai_model_edit)
                        .placeholder(s.ai_config.provider.default_model())
                        .on_edit(|s: &mut AppState| &mut s.ai_model_edit)
                        .build(k)
                        .key("ai-model-input")
                        .w_full(),
                )
                .child(model_presets_row(s, t)),
        )
        .child(
            col()
                .w_full()
                .gap(6.0)
                .child(
                    row()
                        .w_full()
                        .gap(10.0)
                        .justify_between()
                        .items_center()
                        .flex_wrap()
                        .child(
                            text(if s.ai_config.provider.requires_key() {
                                "3. API KEY"
                            } else {
                                "3. API KEY (OPTIONAL FOR LOCAL OLLAMA)"
                            })
                            .font(small_caps(10.5))
                            .color(t.ink_muted),
                        )
                        .child(paper_secondary_btn(key_button_label, t, move |_: &mut AppState| {
                            open_external_url(key_url)
                        })),
                )
                .child(
                    TextInput::new(&s.ai_key_edit)
                        .secure()
                        .placeholder("Paste your API key...")
                        .on_edit(|s: &mut AppState| &mut s.ai_key_edit)
                        .build(k)
                        .key("ai-key-input")
                        .w_full(),
                )
                .children(opencode_hint.map(|h| {
                    text(h)
                        .font(serif(12.5, 400.0).lh(18.0))
                        .color(t.ink)
                        .w_full()
                        .wrap()
                }))
                .child(
                    text(env_hint)
                        .font(italic_num(12.0, 400.0))
                        .color(t.ink_muted)
                        .w_full()
                        .wrap(),
                ),
        )
        .child(
            col()
                .w_full()
                .gap(6.0)
                .child(
                    text("4. CUSTOM ENDPOINT (OPTIONAL)")
                        .font(small_caps(10.5))
                        .color(t.ink_muted),
                )
                .child(
                    TextInput::new(&s.ai_endpoint_edit)
                        .placeholder(s.ai_config.provider.default_endpoint())
                        .on_edit(|s: &mut AppState| &mut s.ai_endpoint_edit)
                        .build(k)
                        .key("ai-endpoint-input")
                        .w_full(),
                ),
        );

    if let Some(banner) = &s.ai_saved_banner {
        sheet = sheet.child(
            row()
                .w_full()
                .padding(12.0)
                .radius(4.0)
                .fill(t.sage_tint)
                .border(1.0, t.sage)
                .child(
                    text(banner.clone())
                        .font(serif(13.0, 600.0))
                        .color(t.sage)
                        .w_full()
                        .wrap(),
                ),
        );
    }

    sheet = sheet.child(
        row()
            .w_full()
            .justify_end()
            .pt(6.0)
            .child(paper_primary_btn(
                "SAVE SETTINGS",
                t.terracotta,
                t.terracotta_dark,
                t,
                false,
                |s: &mut AppState| s.save_ai_settings(),
            )),
    );

    sheet
}

#[cfg(not(target_arch = "wasm32"))]
fn desktop_updates_card(s: &AppState, t: &WorkbenchTheme, ly: LayoutCtx) -> El {
    use crate::updater::{CURRENT_VERSION, InstallKind, UpdateStatus};

    let compact = ly.is_compact();
    let (stamp_label, stamp_fg, stamp_bg, status_line, detail_line) = match &s.update_status {
        UpdateStatus::Idle => (
            format!("v{CURRENT_VERSION}"),
            t.teal,
            t.teal_tint,
            format!(
                "Running Kube-Kats Field Manual v{CURRENT_VERSION} ({}).",
                s.install_kind.label()
            ),
            Some(
                "Checks GitHub Releases automatically on launch and verifies SHA-256 checksums before updating."
                    .to_string(),
            ),
        ),
        UpdateStatus::Checking { .. } => (
            "CHECKING".to_string(),
            t.teal,
            t.teal_tint,
            "Checking GitHub Releases for a newer version…".to_string(),
            None,
        ),
        UpdateStatus::UpToDate => (
            "UP TO DATE".to_string(),
            t.sage,
            t.sage_tint,
            format!("You're on the latest version (v{CURRENT_VERSION})."),
            None,
        ),
        UpdateStatus::Available { release, .. } => (
            format!("v{} AVAILABLE", release.version),
            t.ochre_dark,
            t.ochre_tint,
            format!(
                "Version {} is ready to install (current: v{CURRENT_VERSION}).",
                release.version
            ),
            release.notes_preview.clone(),
        ),
        UpdateStatus::Installing { release, stage } => (
            "UPDATING".to_string(),
            t.teal,
            t.teal_tint,
            format!("Installing v{} — {stage}…", release.version),
            Some("Study progress and AI settings are saved outside the app and stay intact.".to_string()),
        ),
        UpdateStatus::Installed { version, .. } => (
            "RESTART READY".to_string(),
            t.sage,
            t.sage_tint,
            format!("Updated to v{version}. Restart to launch the new version."),
            None,
        ),
        UpdateStatus::Error { message, .. } => (
            "CHECK FAILED".to_string(),
            t.rose,
            t.rose_tint,
            message.clone(),
            Some("You can still download the latest release directly from GitHub.".to_string()),
        ),
    };

    let mut actions = row().w_full().gap(10.0).justify_end().center_y().flex_wrap();
    actions = actions.child(paper_secondary_btn(
        "GITHUB RELEASES",
        t,
        |s: &mut AppState| s.open_update_release_page(),
    ));

    match &s.update_status {
        UpdateStatus::Available { release, .. } => {
            if release.can_self_update() {
                actions = actions.child(paper_primary_btn(
                    format!("UPDATE TO v{}", release.version),
                    t.terracotta,
                    t.terracotta_dark,
                    t,
                    false,
                    |s: &mut AppState| s.install_available_update(),
                ));
            } else {
                actions = actions.child(paper_primary_btn(
                    "DOWNLOAD RELEASE",
                    t.terracotta,
                    t.terracotta_dark,
                    t,
                    false,
                    |s: &mut AppState| s.open_update_download_url(),
                ));
            }
        }
        UpdateStatus::Installed {
            relaunch_target: Some(_),
            ..
        } => {
            actions = actions.child(paper_primary_btn(
                "RESTART TO APPLY",
                t.sage,
                t.sage_dark,
                t,
                false,
                |s: &mut AppState| s.restart_to_apply_update(),
            ));
        }
        UpdateStatus::Error {
            release: Some(rel), ..
        } if rel.can_self_update() => {
            actions = actions.child(paper_primary_btn(
                "RETRY UPDATE",
                t.terracotta,
                t.terracotta_dark,
                t,
                false,
                |s: &mut AppState| s.install_available_update(),
            ));
        }
        _ => {
            let busy = s.update_status.is_busy();
            actions = actions.child(paper_primary_btn(
                if busy {
                    "CHECKING..."
                } else {
                    "CHECK FOR UPDATES"
                },
                t.teal,
                t.teal_dark,
                t,
                busy,
                |s: &mut AppState| s.check_for_updates(false),
            ));
        }
    }

    let mut card = col()
        .key("desktop-updates-card")
        .w_full()
        .max_w(780.0)
        .padding(ly.card_pad())
        .gap(14.0)
        .paper_card(t)
        .child(
            row()
                .w_full()
                .gap(14.0)
                .justify_between()
                .items_start()
                .flex_wrap()
                .child(
                    row()
                        .grow(1.0)
                        .min_w(220.0)
                        .gap(12.0)
                        .items_start()
                        .child(cut_paper_icon(
                            PaperIconKind::Compass,
                            t.ochre,
                            t,
                            if compact { 26.0 } else { 32.0 },
                        ))
                        .child(
                            col()
                                .grow(1.0)
                                .min_w(0.0)
                                .gap(3.0)
                                .child(
                                    text("DESKTOP APP & UPDATES")
                                        .font(small_caps(10.0))
                                        .color(t.terracotta),
                                )
                                .child(
                                    text(format!("Kube-Kats v{CURRENT_VERSION}"))
                                        .font(
                                            serif(if compact { 18.0 } else { 20.0 }, 700.0)
                                                .tracking(-0.2),
                                        )
                                        .color(t.ink)
                                        .w_full()
                                        .wrap(),
                                )
                                .child(
                                    text(status_line)
                                        .font(serif(13.0, 400.0).lh(19.0))
                                        .color(t.ink_body)
                                        .w_full()
                                        .wrap(),
                                ),
                        ),
                )
                .child(paper_stamp(stamp_label, stamp_fg, stamp_bg, t)),
        );

    if let Some(detail) = detail_line {
        card = card.child(
            text(detail)
                .font(italic_num(12.0, 400.0).lh(17.0))
                .color(t.ink_muted)
                .w_full()
                .wrap(),
        );
    }

    if s.install_kind == InstallKind::HomebrewCask {
        card = card.child(
            row()
                .w_full()
                .px(12.0)
                .py(9.0)
                .radius(4.0)
                .fill(t.teal_tint)
                .border(1.0, t.ink_rule)
                .child(
                    text("Homebrew install detected — you can also upgrade from your terminal with: brew upgrade --cask kube-kats")
                        .font(italic_num(12.0, 500.0).lh(17.0))
                        .color(t.ink)
                        .w_full()
                        .wrap(),
                ),
        );
    }

    card.child(neatline_rule(t)).child(actions)
}
