use crate::ai::AiProvider;
use crate::paper::{PaperIconKind, cut_paper_icon, neatline_rule};
use crate::state::AppState;
use crate::theme::{PaperExt, WorkbenchTheme, italic_num, serif, small_caps};
use crate::ui::{LayoutCtx, paper_primary_btn, paper_stamp};
use rune::{El, ScrollSpec, col, el, row, text};
use rune_kit::{Kit, TextInput};

pub fn view(s: &AppState, t: &WorkbenchTheme, k: &Kit, ly: LayoutCtx) -> El {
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

    #[cfg(target_arch = "wasm32")]
    let storage_note = "Use your own OpenAI, Anthropic Claude, Google Gemini, or local Ollama subscription. Keys stay locally in this browser's localStorage and are sent directly to your chosen provider.";
    #[cfg(not(target_arch = "wasm32"))]
    let storage_note = "Use your own OpenAI, Anthropic Claude, Google Gemini, or local Ollama subscription. Keys are stored locally in ~/.config/kcsa-workbench/state.json.";

    #[cfg(target_arch = "wasm32")]
    let env_hint = if matches!(s.ai_config.provider, AiProvider::Ollama) {
        "Local Ollama from a browser requires starting Ollama with OLLAMA_ORIGINS=*."
            .to_string()
    } else {
        "Stored only in this browser's localStorage — never sent to k8sec.dev servers.".to_string()
    };
    #[cfg(not(target_arch = "wasm32"))]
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
                .child(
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
                                    text("Connect Your AI Tutor")
                                        .font(serif(if compact { 20.0 } else { 24.0 }, 700.0).tracking(-0.3))
                                        .color(t.ink)
                                        .w_full()
                                        .wrap(),
                                )
                                .child(
                                    text(storage_note)
                                        .font(serif(13.0, 400.0).lh(19.0))
                                        .color(t.ink_muted)
                                        .w_full()
                                        .wrap(),
                                ),
                        ),
                )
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
                ),
        )
        .child(
            col()
                .w_full()
                .gap(6.0)
                .child(
                    text(if s.ai_config.provider.requires_key() {
                        "3. API KEY"
                    } else {
                        "3. API KEY (OPTIONAL FOR LOCAL OLLAMA)"
                    })
                    .font(small_caps(10.5))
                    .color(t.ink_muted),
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

    col()
        .w_full()
        .h_full()
        .pl(ly.page_px() + ly.safe_left())
        .pr(ly.page_px() + ly.safe_right())
        .pt(24.0)
        .pb(24.0 + ly.safe_bottom())
        .items_center()
        .scroll(ScrollSpec::default())
        .child(sheet)
}
