#[cfg(not(target_arch = "wasm32"))]
use crate::ai::ChatRole;
use crate::art::art;
use crate::memes::{comic_for_question, correct_quip, wrong_quip};
use crate::model::{Question, SessionMode};
use crate::paper::{PaperIconKind, cut_paper_icon, neatline_rule, torn_header_ribbon};
use crate::state::{AppState, Screen, VisualTab};
use crate::theme::{PaperExt, WorkbenchTheme, italic_num, serif, small_caps};
use crate::ui::{LayoutCtx, paper_primary_btn, paper_secondary_btn, paper_stamp};
use rune::{El, ScrollSpec, SurfaceFit, col, el, row, text};
use rune_kit::markdown::MarkdownStyle;
use rune_kit::{Kit, Markdown, TextInput};

/// Papercraft Open-Book Study Spread:
/// - Wide (>= 1020pt): Two-page side-by-side spread (Question left, Comic + Diagram / YAML / AI right)
/// - Narrow/Split (< 1020pt): Single clean vertical scroll stacking Question above Visual card
pub fn view(s: &AppState, t: &WorkbenchTheme, k: &Kit, ly: LayoutCtx) -> El {
    let Some(q) = s.current_question() else {
        return col()
            .w_full()
            .h_full()
            .center()
            .gap(14.0)
            .child(
                text("Study deck complete")
                    .font(serif(22.0, 700.0))
                    .color(t.ink),
            )
            .child(paper_primary_btn(
                "RETURN TO INDEX",
                t.teal,
                t.teal_dark,
                t,
                false,
                |s: &mut AppState| s.screen = Screen::Learn,
            ));
    };

    let total = s.session_questions.len();
    let idx = s.current_idx;
    let selected = s.answers.get(&q.id).cloned().unwrap_or_default();
    let is_revealed = s.mode != SessionMode::TimedExam && s.revealed.contains(&q.id);
    let is_flagged = s.flagged.contains(&q.id);
    let side_by_side = ly.width >= 1020.0;
    let compact = ly.is_compact();

    let progress_frac = ((idx + if is_revealed { 1 } else { 0 }) as f32 / total.max(1) as f32)
        .clamp(0.03, 1.0);

    let safe_top = ly.safe_top();
    let top_h = 70.0 + safe_top;
    let top_bar = el()
        .w_full()
        .h(top_h)
        .child(torn_header_ribbon(t, top_h))
        .child(
            row()
                .absolute(0.0, safe_top)
                .w_full()
                .h(58.0)
                .pl(ly.header_leading())
                .pr(ly.header_trailing())
                .gap(if compact { 10.0 } else { 18.0 })
                .center_y()
                .child(
                    el().key("study-exit")
                        .px(if compact { 9.0 } else { 11.0 })
                        .py(6.0)
                        .radius(4.0)
                        .fill(t.teal_dark.alpha(0.42))
                        .border(1.0, t.core.alpha(0.32))
                        .paper_press()
                        .on_press(|s: &mut AppState| s.screen = Screen::Learn)
                        .child(
                            text(if compact { "← BACK" } else { "← INDEX" })
                                .font(small_caps(10.0))
                                .color(t.core),
                        ),
                )
                .child(
                    el().key("study-progress-track")
                        .grow(1.0)
                        .h(8.0)
                        .radius(3.0)
                        .fill(t.teal_dark.alpha(0.55))
                        .border(1.0, t.core.alpha(0.28))
                        .child(
                            el().key("study-progress-fill")
                                .w_frac(progress_frac)
                                .h_full()
                                .radius(2.0)
                                .fill(t.ochre)
                                .smooth_spring(),
                        ),
                )
                .child(
                    row()
                        .gap(8.0)
                        .center_y()
                        .child(if s.mode == SessionMode::TimedExam {
                            let mins = s.time_left_secs / 60;
                            let secs = s.time_left_secs % 60;
                            text(format!("{mins:02}:{secs:02}"))
                                .font(italic_num(13.5, 700.0))
                                .color(if s.time_left_secs < 300 {
                                    t.ochre
                                } else {
                                    t.core
                                })
                        } else {
                            text(format!("{} / {}", idx + 1, total))
                                .font(italic_num(13.5, 600.0))
                                .color(t.core)
                        })
                        .child(
                            el().key("study-flag")
                                .px(if compact { 9.0 } else { 11.0 })
                                .py(6.0)
                                .radius(4.0)
                                .fill(if is_flagged {
                                    t.ochre
                                } else {
                                    t.teal_dark.alpha(0.42)
                                })
                                .border(1.0, t.core.alpha(0.35))
                                .paper_press()
                                .on_press(|s: &mut AppState| s.toggle_flag_current())
                                .child(
                                    text(if is_flagged {
                                        "FLAGGED"
                                    } else if compact {
                                        "FLAG"
                                    } else {
                                        "FLAG (F)"
                                    })
                                    .font(small_caps(9.5))
                                    .color(if is_flagged { t.ink } else { t.core }),
                                ),
                        ),
                ),
        );

    let left_pane = question_page(q, &selected, is_revealed, t, ly, side_by_side);
    let right_pane = visual_page(s, q, is_revealed, t, k, ly, side_by_side);
    let bottom_dock = bottom_action_dock(s, q, &selected, is_revealed, t, ly);

    let body = if side_by_side {
        row()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .px(24.0)
            .py(18.0)
            .gap(20.0)
            .child(left_pane)
            .child(right_pane)
    } else {
        col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .px(ly.page_px())
            .py(14.0)
            .gap(16.0)
            .scroll(ScrollSpec::default())
            .child(left_pane)
            .child(right_pane)
    };

    col()
        .w_full()
        .h_full()
        .fill(t.page)
        .child(top_bar)
        .child(body)
        .child(bottom_dock)
}

fn question_page(
    q: &Question,
    selected: &[usize],
    is_revealed: bool,
    t: &WorkbenchTheme,
    ly: LayoutCtx,
    side_by_side: bool,
) -> El {
    let compact = ly.is_compact();
    let eyebrow = row()
        .w_full()
        .gap(8.0)
        .center_y()
        .flex_wrap()
        .child(paper_stamp(&q.subdomain, t.teal, t.teal_tint, t))
        .child(
            text(if q.is_multi_select() {
                format!("Select {}", q.correct_answers.len())
            } else {
                q.domain.clone()
            })
            .font(italic_num(12.5, 500.0))
            .color(t.ink_muted),
        );

    let prompt = text(q.question.clone())
        .font(serif(if compact { 17.5 } else { 20.5 }, 700.0).lh(if compact { 24.5 } else { 29.0 }).tracking(-0.25))
        .color(t.ink)
        .w_full()
        .wrap();

    let mut options_col = col().w_full().gap(10.0);
    for (i, opt) in q.options.iter().enumerate() {
        let num = i + 1;
        let is_sel = selected.contains(&i);
        let is_corr = q.correct_answers.contains(&i);

        let (fill, badge_bg, badge_fg, text_fg) = if is_revealed {
            if is_corr {
                (t.sage_tint, t.sage, t.core, t.ink)
            } else if is_sel {
                (t.rose_tint, t.rose, t.core, t.ink)
            } else {
                (t.card, t.page, t.ink_muted, t.ink_muted)
            }
        } else if is_sel {
            (t.terracotta_tint, t.terracotta, t.core, t.ink)
        } else {
            (t.card, t.page, t.ink_muted, t.ink_body)
        };

        let mut card = row()
            .key(format!("opt-{}-{}", q.id, i))
            .w_full()
            .px(if compact { 12.0 } else { 15.0 })
            .py(if compact { 11.0 } else { 13.0 })
            .gap(12.0)
            .center_y()
            .paper_card_nested(t)
            .fill(fill)
            .hover_fill(if is_revealed || is_sel {
                fill
            } else {
                t.card_hover
            })
            .child(
                el().size(26.0, 26.0)
                    .radius(3.0)
                    .fill(badge_bg)
                    .border(1.0, t.ink_cut.alpha(0.65))
                    .center()
                    .child(
                        text(if is_revealed && is_corr {
                            "✓".to_string()
                        } else if is_revealed && is_sel && !is_corr {
                            "✕".to_string()
                        } else {
                            num.to_string()
                        })
                        .font(italic_num(13.0, 700.0))
                        .color(badge_fg),
                    ),
            )
            .child(
                text(opt.clone())
                    .font(serif(if compact { 13.5 } else { 14.5 }, 400.0).lh(20.5))
                    .color(text_fg)
                    .grow(1.0)
                    .min_w(0.0)
                    .wrap(),
            );

        if !is_revealed {
            card = card
                .paper_tile_press()
                .on_press(move |s: &mut AppState| s.select_option(i));
        }

        options_col = options_col.child(card);
    }

    let inner = col()
        .key(format!("q-slide-{}", q.id))
        .w_full()
        .gap(14.0)
        .question_slide_transition()
        .child(eyebrow)
        .child(prompt)
        .child(neatline_rule(t))
        .child(options_col);

    if side_by_side {
        col()
            .w_frac(0.50)
            .h_full()
            .min_w(0.0)
            .min_h(0.0)
            .padding(24.0)
            .paper_card(t)
            .scroll(ScrollSpec::default())
            .child(inner)
    } else {
        col()
            .w_full()
            .padding(ly.card_pad())
            .paper_card(t)
            .child(inner)
    }
}

fn visual_page(
    s: &AppState,
    q: &Question,
    is_revealed: bool,
    t: &WorkbenchTheme,
    k: &Kit,
    ly: LayoutCtx,
    side_by_side: bool,
) -> El {
    let compact = ly.is_compact();
    let tab_btn = |label: &'static str, tab: VisualTab, active: bool| -> El {
        el().key(format!("vseg-{label}"))
            .px(if compact { 10.0 } else { 12.0 })
            .py(6.5)
            .radius(3.0)
            .fill(if active { t.terracotta } else { t.page })
            .border(1.0, t.ink_cut.alpha(if active { 0.8 } else { 0.45 }))
            .smooth_spring()
            .paper_press()
            .on_press(move |s: &mut AppState| s.visual_tab = tab)
            .child(
                text(label)
                    .font(small_caps(if compact { 9.5 } else { 10.5 }))
                    .color(if active { t.core } else { t.ink }),
            )
    };

    let atlas_id = q.atlas_topic_id.clone();
    let zoom_title = q.diagram_title.clone();
    let zoom_src = q.diagram_mermaid.clone();

    let toolbar = row()
        .w_full()
        .justify_between()
        .center_y()
        .gap(8.0)
        .flex_wrap()
        .child(
            row()
                .gap(6.0)
                .flex_wrap()
                .child(tab_btn(
                    if compact { "COMIC" } else { "COMIC & DIAGRAM" },
                    VisualTab::Diagram,
                    s.visual_tab == VisualTab::Diagram,
                ))
                .child(tab_btn(
                    "YAML DIFF",
                    VisualTab::DeepDive,
                    s.visual_tab == VisualTab::DeepDive,
                ))
                .child(tab_btn(
                    "AI TUTOR",
                    VisualTab::AiTutor,
                    s.visual_tab == VisualTab::AiTutor,
                )),
        )
        .child(
            row()
                .gap(6.0)
                .child(paper_secondary_btn(
                    if compact { "ZOOM" } else { "ZOOM (D)" },
                    t,
                    move |s: &mut AppState| {
                        s.zoomed_mermaid = Some((zoom_title.clone(), zoom_src.clone()));
                    },
                ))
                .child(paper_secondary_btn("STUDY GUIDE ↗", t, move |s: &mut AppState| {
                    s.open_atlas_chapter(&atlas_id);
                })),
        );

    let md_style = MarkdownStyle::from_kit(k);

    let comic_w = if side_by_side {
        ((ly.width - 68.0) * 0.50 - 52.0).clamp(260.0, 560.0)
    } else {
        (ly.width - ly.page_px() * 2.0 - ly.card_pad() * 2.0 - 8.0).clamp(240.0, 620.0)
    };
    let comic_h = comic_w * (9.0 / 16.0);

    let body = match s.visual_tab {
        VisualTab::Diagram => {
            let comic = comic_for_question(q);
            let comic_title = comic.title.to_string();
            let comic_punchline = comic.punchline.to_string();
            let comic_key = comic.art_key;

            let comic_panel = col()
                .key(format!("drill-comic-{}-{}", q.id, comic.id))
                .w_full()
                .gap(8.0)
                .child(
                    row()
                        .w_full()
                        .gap(8.0)
                        .justify_between()
                        .center_y()
                        .child(
                            text(format!("KUBE-KAT COMIC · {}", comic.title.to_uppercase()))
                                .font(small_caps(9.5))
                                .color(t.terracotta)
                                .grow(1.0)
                                .min_w(0.0)
                                .wrap(),
                        )
                        .child(
                            text(if compact { "Tap to zoom" } else { "Click to zoom (C)" })
                                .font(italic_num(11.0, 500.0))
                                .color(t.ink_muted),
                        ),
                )
                .child(
                    col()
                        .w_full()
                        .items_center()
                        .paper_tile_press()
                        .on_press(move |s: &mut AppState| {
                            s.zoomed_comic = Some((
                                comic_title.clone(),
                                comic_punchline.clone(),
                                comic_key,
                            ));
                        })
                        .child(
                            el().w(comic_w)
                                .h(comic_h)
                                .radius(5.0)
                                .pixels_fit(art().get(comic_key), SurfaceFit::Fit),
                        ),
                )
                .child(
                    row()
                        .w_full()
                        .px(12.0)
                        .py(8.0)
                        .radius(3.0)
                        .fill(t.teal_tint.alpha(0.75))
                        .child(
                            text(comic.punchline)
                                .font(italic_num(12.5, 600.0).lh(18.0))
                                .color(t.ink)
                                .w_full()
                                .wrap(),
                        ),
                );

            let diagram_el =
                rune_kit::mermaid::render(&q.diagram_mermaid, &md_style).unwrap_or_else(|| {
                    text(q.diagram_mermaid.clone())
                        .font(serif(12.5, 400.0))
                        .color(t.ink_muted)
                });

            let mut notes = col().w_full().gap(6.0);
            if is_revealed || s.mode != SessionMode::TimedExam {
                let skip_n = if is_revealed { 0 } else { 1 };
                let items: Vec<&String> = q.key_takeaways.iter().skip(skip_n).collect();
                if !items.is_empty() {
                    notes = notes.child(neatline_rule(t)).child(
                        text("FIELD NOTES")
                            .font(small_caps(10.5))
                            .color(t.terracotta),
                    );
                    for tk in items {
                        notes = notes.child(
                            text(format!("—  {tk}"))
                                .font(serif(13.5, 400.0).lh(20.0))
                                .color(t.ink_body)
                                .w_full()
                                .wrap(),
                        );
                    }
                }
            }

            let mut c = col()
                .w_full()
                .gap(16.0)
                .child(comic_panel)
                .child(neatline_rule(t))
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            text(q.diagram_title.clone())
                                .font(serif(16.0, 700.0))
                                .color(t.ink)
                                .w_full()
                                .wrap(),
                        )
                        .child(
                            text(q.diagram_caption.clone())
                                .font(serif(13.0, 400.0).lh(19.0))
                                .color(t.ink_muted)
                                .w_full()
                                .wrap(),
                        ),
                )
                .child(col().w_full().items_center().child(diagram_el))
                .child(notes);

            if side_by_side {
                c = c.grow(1.0).min_h(0.0).scroll(ScrollSpec::default());
            }
            c
        }
        VisualTab::DeepDive => {
            if s.mode == SessionMode::TimedExam && !is_revealed {
                col()
                    .w_full()
                    .py(36.0)
                    .center()
                    .gap(8.0)
                    .child(
                        text("Sealed during Examination")
                            .font(serif(18.0, 700.0))
                            .color(t.ink),
                    )
                    .child(
                        text("Submit your exam to open YAML hardening diffs and full explanations.")
                            .font(serif(13.5, 400.0))
                            .color(t.ink_muted)
                            .w_full()
                            .wrap(),
                    )
            } else {
                let md = q.rich_deep_dive_markdown();
                let mut c = col()
                    .w_full()
                    .child(Markdown::new(&md).build(k).key(format!("dd-md-{}", q.id)));
                if side_by_side {
                    c = c.grow(1.0).min_h(0.0).scroll(ScrollSpec::default());
                }
                c
            }
        }
        VisualTab::AiTutor => ai_tutor_tab(s, q, t, k, side_by_side),
    };

    if side_by_side {
        col()
            .w_frac(0.50)
            .h_full()
            .min_w(0.0)
            .min_h(0.0)
            .padding(24.0)
            .gap(14.0)
            .paper_card(t)
            .child(toolbar)
            .child(neatline_rule(t))
            .child(
                col()
                    .key(format!("vpanel-{}-{:?}", q.id, s.visual_tab))
                    .w_full()
                    .grow(1.0)
                    .min_h(0.0)
                    .panel_blur_transition()
                    .child(body),
            )
    } else {
        col()
            .w_full()
            .padding(ly.card_pad())
            .gap(14.0)
            .paper_card(t)
            .child(toolbar)
            .child(neatline_rule(t))
            .child(
                col()
                    .key(format!("vpanel-{}-{:?}", q.id, s.visual_tab))
                    .w_full()
                    .panel_blur_transition()
                    .child(body),
            )
    }
}

fn bottom_action_dock(
    s: &AppState,
    q: &Question,
    selected: &[usize],
    is_revealed: bool,
    t: &WorkbenchTheme,
    ly: LayoutCtx,
) -> El {
    let is_last = s.current_idx + 1 >= s.session_questions.len();
    let compact = ly.is_compact();

    if is_revealed {
        let correct = q.is_correct(selected);
        let (dock_bg, title_fg, btn_bg, btn_edge) = if correct {
            (t.sage_tint, t.sage, t.sage, t.sage_dark)
        } else {
            (t.rose_tint, t.rose, t.rose, t.rose_dark)
        };

        let portrait_size = if compact { 46.0 } else { 64.0 };
        let feedback_info = row()
            .grow(1.0)
            .min_w(0.0)
            .gap(if compact { 10.0 } else { 16.0 })
            .center_y()
            .child(
                el().size(portrait_size, portrait_size)
                    .radius(5.0)
                    .border(1.2, t.ink_cut)
                    .pixels_fit(
                        if correct {
                            &art().cat_victory
                        } else {
                            &art().cat_panic
                        },
                        SurfaceFit::Fit,
                    ),
            )
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(3.0)
                    .child(
                        text(if correct {
                            correct_quip(q.id, &q.domain)
                        } else {
                            wrong_quip(q.id, &q.subdomain)
                        })
                        .font(serif(if compact { 13.5 } else { 14.5 }, 700.0).lh(18.5))
                        .color(title_fg)
                        .w_full()
                        .wrap(),
                    )
                    .child(
                        text(q.explanation.clone())
                            .font(serif(if compact { 12.0 } else { 13.0 }, 400.0).lh(17.5))
                            .color(t.ink)
                            .w_full()
                            .wrap(),
                    ),
            );

        let actions = row()
            .gap(8.0)
            .center_y()
            .child(paper_secondary_btn("ASK AI", t, |s: &mut AppState| {
                s.ask_ai_tutor(
                    "Explain clearly why the correct answer is right and why each distractor fails in Kubernetes.".into(),
                );
            }))
            .child(paper_primary_btn(
                if is_last { "FINISH DECK" } else { "NEXT CARD →" },
                btn_bg,
                btn_edge,
                t,
                false,
                |s: &mut AppState| s.next_question(),
            ));

        let safe_bottom = ly.safe_bottom();
        return if compact {
            col()
                .key(format!("dock-feedback-{}", q.id))
                .w_full()
                .pl(16.0 + ly.safe_left())
                .pr(16.0 + ly.safe_right())
                .pt(12.0)
                .pb(12.0 + safe_bottom)
                .gap(10.0)
                .fill(dock_bg)
                .border_sides([1.5, 0.0, 0.0, 0.0], t.ink_cut.alpha(0.6))
                .dock_slide_transition()
                .child(feedback_info)
                .child(row().w_full().justify_end().child(actions))
        } else {
            row()
                .key(format!("dock-feedback-{}", q.id))
                .w_full()
                .pl(28.0 + ly.safe_left())
                .pr(28.0 + ly.safe_right())
                .pt(14.0)
                .pb(14.0 + safe_bottom)
                .gap(18.0)
                .center_y()
                .justify_between()
                .fill(dock_bg)
                .border_sides([1.5, 0.0, 0.0, 0.0], t.ink_cut.alpha(0.6))
                .dock_slide_transition()
                .child(feedback_info)
                .child(actions)
        };
    }

    let has_selection = !selected.is_empty();
    let is_exam = s.mode == SessionMode::TimedExam;
    let safe_bottom = ly.safe_bottom();

    let mut left_group = row()
        .gap(12.0)
        .center_y()
        .child(if s.current_idx > 0 {
            paper_secondary_btn(
                if compact { "← PREV" } else { "← PREVIOUS" },
                t,
                |s: &mut AppState| s.prev_question(),
            )
        } else {
            paper_secondary_btn("SKIP", t, |s: &mut AppState| s.next_question())
        });

    if ly.is_wide() {
        left_group = left_group.child(
            text("Keys: 1–5 select · Enter check · C zoom comic · D zoom diagram")
                .font(italic_num(12.5, 400.0))
                .color(t.ink_muted),
        );
    }

    row()
        .w_full()
        .min_h(68.0 + safe_bottom)
        .pl((if compact { 16.0 } else { 28.0 }) + ly.safe_left())
        .pr((if compact { 16.0 } else { 28.0 }) + ly.safe_right())
        .pt(12.0)
        .pb(12.0 + safe_bottom)
        .justify_between()
        .center_y()
        .fill(t.card)
        .border_sides([1.25, 0.0, 0.0, 0.0], t.ink_rule)
        .child(left_group)
        .child(if is_exam {
            row()
                .gap(8.0)
                .child(paper_secondary_btn(
                    if compact { "FINISH" } else { "FINISH EXAM" },
                    t,
                    |s: &mut AppState| {
                        s.finish_or_review();
                    },
                ))
                .child(paper_primary_btn(
                    if is_last { "REVIEW & SUBMIT" } else { "NEXT →" },
                    t.teal,
                    t.teal_dark,
                    t,
                    false,
                    |s: &mut AppState| s.next_question(),
                ))
        } else {
            paper_primary_btn(
                "CHECK ANSWER",
                t.terracotta,
                t.terracotta_dark,
                t,
                !has_selection,
                |s: &mut AppState| s.reveal_current(),
            )
        })
}

const QUICK_PROMPTS: [(&str, &str); 4] = [
    (
        "EXPLAIN SIMPLY",
        "Explain this Kubernetes security concept simply with a concrete mental model.",
    ),
    (
        "WHY OTHERS FAIL",
        "Break down why the correct answer is right and why each incorrect option is wrong.",
    ),
    (
        "WALK DIAGRAM",
        "Walk me step-by-step through the architecture diagram for this question.",
    ),
    (
        "YAML LAB",
        "Give me a short hands-on YAML manifest or kubectl command to see this in action.",
    ),
];

fn quick_prompt_chips(t: &WorkbenchTheme) -> El {
    let mut chips = row().w_full().gap(6.0).flex_wrap();
    for (label, prompt) in QUICK_PROMPTS {
        chips = chips.child(
            el().key(format!("qp-{label}"))
                .px(10.0)
                .py(5.5)
                .radius(3.0)
                .fill(t.page)
                .border(1.0, t.ink_cut.alpha(0.55))
                .paper_press()
                .on_press(move |s: &mut AppState| s.ask_ai_tutor(prompt.to_string()))
                .child(text(label).font(small_caps(9.5)).color(t.ink)),
        );
    }
    chips
}

/// Web build: no built-in chat. Pick an AI app, then a quick prompt or a typed
/// question opens that app with the question's context filled in.
#[cfg(target_arch = "wasm32")]
fn ai_tutor_tab(
    s: &AppState,
    _q: &Question,
    t: &WorkbenchTheme,
    k: &Kit,
    _side_by_side: bool,
) -> El {
    let app = s.ai_config.handoff_app;
    let mut c = col()
        .w_full()
        .gap(12.0)
        .child(
            col()
                .w_full()
                .padding(16.0)
                .gap(10.0)
                .paper_card_nested(t)
                .fill(t.page)
                .child(
                    row()
                        .gap(10.0)
                        .center_y()
                        .child(cut_paper_icon(PaperIconKind::Lantern, t.teal, t, 22.0))
                        .child(
                            text("Ask in your AI app")
                                .font(serif(15.5, 700.0))
                                .color(t.ink),
                        ),
                )
                .child(
                    text("Opens a new chat with this question, its options, and your ask already filled in.")
                        .font(serif(12.5, 400.0).lh(18.0))
                        .color(t.ink_muted)
                        .w_full()
                        .wrap(),
                )
                .child(crate::ui::ai_settings::handoff_app_picker(s, t)),
        )
        .child(quick_prompt_chips(t));

    if let Some(note) = &s.ai_handoff_note {
        c = c.child(
            row()
                .w_full()
                .padding(12.0)
                .radius(4.0)
                .fill(t.sage_tint)
                .border(1.0, t.sage)
                .child(
                    text(note.clone())
                        .font(serif(12.5, 500.0))
                        .color(t.sage)
                        .w_full()
                        .wrap(),
                ),
        );
    }

    c.child(
        row()
            .w_full()
            .gap(8.0)
            .center_y()
            .child(
                TextInput::new(&s.ai_prompt_edit)
                    .placeholder("Ask about RBAC, Admission, NetworkPolicy, etcd...")
                    .on_edit(|s: &mut AppState| &mut s.ai_prompt_edit)
                    .on_submit(|s: &mut AppState, _tx| {
                        let prompt = s.ai_prompt_edit.text.clone();
                        s.ask_ai_tutor(prompt);
                    })
                    .build(k)
                    .key("ai-prompt-input")
                    .grow(1.0)
                    .min_w(0.0),
            )
            .child(paper_primary_btn(
                format!("ASK {} ↗", app.label().to_uppercase()),
                t.teal,
                t.teal_dark,
                t,
                false,
                |s: &mut AppState| {
                    let prompt = s.ai_prompt_edit.text.clone();
                    s.ask_ai_tutor(prompt);
                },
            )),
    )
}

#[cfg(not(target_arch = "wasm32"))]
fn ai_tutor_tab(
    s: &AppState,
    q: &Question,
    t: &WorkbenchTheme,
    k: &Kit,
    side_by_side: bool,
) -> El {
    let chips = quick_prompt_chips(t);

    let mut history_col = col().w_full().gap(10.0);

    if !s.ai_config.is_ready() {
        history_col = history_col.child(
            col()
                .w_full()
                .padding(18.0)
                .gap(10.0)
                .paper_card_nested(t)
                .fill(t.page)
                .child(
                    row()
                        .gap(10.0)
                        .center_y()
                        .child(cut_paper_icon(PaperIconKind::Lantern, t.teal, t, 24.0))
                        .child(
                            text("Connect your AI subscription")
                                .font(serif(15.5, 700.0))
                                .color(t.ink),
                        ),
                )
                .child(
                    text("Add your OpenAI, Claude, Gemini, Grok, OpenCode, or local Ollama key to chat with full question and diagram context.")
                        .font(serif(13.0, 400.0).lh(19.0))
                        .color(t.ink_muted)
                        .w_full()
                        .wrap(),
                )
                .child(paper_primary_btn(
                    "CONFIGURE AI TUTOR",
                    t.terracotta,
                    t.terracotta_dark,
                    t,
                    false,
                    |s: &mut AppState| s.screen = Screen::AiSettings,
                )),
        );
    }

    if let Some(msgs) = s.ai_chat.get(&q.id) {
        for (i, msg) in msgs.iter().enumerate() {
            let is_user = msg.role == ChatRole::User;
            let bubble = col()
                .key(format!("ai-msg-{}-{i}", q.id))
                .w_full()
                .padding(14.0)
                .gap(6.0)
                .paper_card_nested(t)
                .fill(if is_user { t.teal_tint } else { t.page })
                .child(
                    text(if is_user { "YOUR NOTE" } else { "TUTOR NOTE" })
                        .font(small_caps(9.5))
                        .color(if is_user { t.teal } else { t.terracotta }),
                )
                .child(
                    Markdown::new(&msg.content)
                        .build(k)
                        .key(format!("ai-md-{}-{i}", q.id)),
                );
            history_col = history_col.child(bubble);
        }
    } else if s.ai_config.is_ready() {
        history_col = history_col.child(
            col()
                .w_full()
                .padding(16.0)
                .gap(4.0)
                .paper_card_nested(t)
                .fill(t.page)
                .child(
                    text(format!(
                        "{} · {}",
                        s.ai_config.provider.label(),
                        s.ai_config.model
                    ))
                    .font(small_caps(10.5))
                    .color(t.sage),
                )
                .child(
                    text("Choose a prompt above or ask anything about this Kubernetes security concept.")
                        .font(serif(13.0, 400.0))
                        .color(t.ink_muted)
                        .w_full()
                        .wrap(),
                ),
        );
    }

    if s.ai_loading {
        history_col = history_col.child(
            row()
                .padding(12.0)
                .radius(4.0)
                .fill(t.ochre_tint)
                .border(1.0, t.ink_rule)
                .child(
                    text("Composing explanation...")
                        .font(italic_num(13.0, 500.0))
                        .color(t.ink),
                ),
        );
    }

    if let Some(err) = &s.ai_error {
        history_col = history_col.child(
            row()
                .w_full()
                .padding(12.0)
                .radius(4.0)
                .fill(t.rose_tint)
                .border(1.0, t.rose)
                .child(
                    text(err.clone())
                        .font(serif(12.5, 500.0))
                        .color(t.rose)
                        .w_full()
                        .wrap(),
                ),
        );
    }

    let composer = row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(
            TextInput::new(&s.ai_prompt_edit)
                .placeholder("Ask about RBAC, Admission, NetworkPolicy, etcd...")
                .on_edit(|s: &mut AppState| &mut s.ai_prompt_edit)
                .on_submit(|s: &mut AppState, _tx| {
                    let prompt = s.ai_prompt_edit.text.clone();
                    s.ask_ai_tutor(prompt);
                })
                .build(k)
                .key("ai-prompt-input")
                .grow(1.0)
                .min_w(0.0),
        )
        .child(paper_primary_btn(
            "SEND",
            t.teal,
            t.teal_dark,
            t,
            s.ai_loading,
            |s: &mut AppState| {
                let prompt = s.ai_prompt_edit.text.clone();
                s.ask_ai_tutor(prompt);
            },
        ));

    if side_by_side {
        col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .gap(12.0)
            .child(chips)
            .child(
                col()
                    .w_full()
                    .grow(1.0)
                    .min_h(0.0)
                    .scroll(ScrollSpec::default())
                    .child(history_col),
            )
            .child(composer)
    } else {
        col()
            .w_full()
            .gap(12.0)
            .child(chips)
            .child(history_col)
            .child(composer)
    }
}
