pub mod ai_settings;
pub mod atlas_view;
pub mod comics_view;
pub mod dashboard;
pub mod exam_flows;
pub mod practice;
pub mod study;

use crate::art::art;
use crate::memes::{ArtKey, comic_for_question};
use crate::paper::{PaperIconKind, cut_paper_icon, torn_header_ribbon};
use crate::state::{AppState, Screen};
use crate::theme::{PaperExt, WorkbenchTheme, italic_num, serif, small_caps};
use rune::{Color, Curve, Cx, Easing, El, Key, Shadow, SurfaceFit, Transition, col, el, row, text};
use rune_kit::markdown::MarkdownStyle;

pub fn root_view(s: &AppState, _cx: &mut Cx<AppState>) -> El {
    let t = WorkbenchTheme::new(s.dark_mode);
    let k = t.kit();

    let in_focus_session = matches!(
        s.screen,
        Screen::Study | Screen::ReviewFlagged | Screen::Results
    );

    let main_view = if in_focus_session {
        let stage = match s.screen {
            Screen::Study => study::view(s, &t, &k)
                .key("stage-study")
                .focus_stage_transition(),
            Screen::ReviewFlagged => exam_flows::review_flagged_view(s, &t, &k)
                .key("stage-review")
                .page_transition(),
            Screen::Results => exam_flows::results_view(s, &t, &k)
                .key("stage-results")
                .page_transition(),
            _ => dashboard::view(s, &t, &k),
        };
        el().key("shell-focus")
            .w_full()
            .h_full()
            .focus_stage_transition()
            .child(stage)
    } else {
        let content = match s.screen {
            Screen::Learn => dashboard::view(s, &t, &k)
                .key("page-learn")
                .page_transition(),
            Screen::Practice => practice::view(s, &t, &k)
                .key("page-practice")
                .page_transition(),
            Screen::Atlas => atlas_view::view(s, &t, &k)
                .key("page-atlas")
                .page_transition(),
            Screen::Comics => comics_view::view(s, &t, &k)
                .key("page-comics")
                .page_transition(),
            Screen::AiSettings => ai_settings::view(s, &t, &k)
                .key("page-ai")
                .page_transition(),
            _ => dashboard::view(s, &t, &k)
                .key("page-learn")
                .page_transition(),
        };

        col()
            .key("shell-tabs")
            .w_full()
            .h_full()
            .focus_stage_transition()
            .child(paper_top_header(s, &t))
            .child(
                el().key("tab-content-host")
                    .w_full()
                    .grow(1.0)
                    .min_h(0.0)
                    .child(content),
            )
    };

    let mut root = col()
        .key("kcsa-root")
        .w_full()
        .h_full()
        .fill(t.page)
        .on_key(|s: &mut AppState, ke, _tx| handle_global_key(s, &ke.key))
        .child(main_view.grow(1.0).min_h(0.0));

    if let Some((title, src)) = &s.zoomed_mermaid {
        root = root.child(diagram_zoom_modal(title, src, &t, &k));
    }

    if let Some((title, punchline, key)) = &s.zoomed_comic {
        root = root.child(comic_zoom_modal(title, punchline, *key, &t));
    }

    root
}

/// Top torn sea-teal paper ribbon with safe macOS traffic-light clearance (`pl(92.0)`).
fn paper_top_header(s: &AppState, t: &WorkbenchTheme) -> El {
    let nav_tab = |label: &'static str, icon: PaperIconKind, active: bool, target: Screen| -> El {
        row()
            .key(format!("ptab-{label}"))
            .px(12.0)
            .py(6.5)
            .gap(7.0)
            .center_y()
            .radius(4.0)
            .fill(if active { t.card } else { t.teal_dark.alpha(0.36) })
            .border(
                1.1,
                if active {
                    t.ink_cut
                } else {
                    t.core.alpha(0.28)
                },
            )
            .box_shadow(Shadow {
                x: 1.0,
                y: if active { 2.0 } else { 0.0 },
                blur: if active { 3.0 } else { 0.0 },
                spread: 0.0,
                color: t.shadow_contact,
                inset: false,
            })
            .smooth_spring()
            .paper_press()
            .on_press(move |s: &mut AppState| s.screen = target)
            .child(cut_paper_icon(
                icon,
                if active { t.terracotta } else { t.ochre },
                t,
                16.0,
            ))
            .child(
                text(label)
                    .font(small_caps(10.5))
                    .color(if active { t.ink } else { t.core }),
            )
    };

    let brand = row()
        .gap(10.0)
        .center_y()
        .on_press(|s: &mut AppState| s.screen = Screen::Learn)
        .child(cut_paper_icon(PaperIconKind::Helm, t.terracotta, t, 26.0))
        .child(
            col()
                .gap(0.0)
                .child(
                    text("KCSA Field Manual")
                        .font(serif(16.0, 700.0).tracking(-0.2))
                        .color(t.core),
                )
                .child(
                    text("VISUAL K8S SECURITY")
                        .font(small_caps(9.0))
                        .color(t.core.alpha(0.78)),
                ),
        );

    let tabs = row()
        .gap(7.0)
        .center_y()
        .child(nav_tab(
            "INDEX",
            PaperIconKind::Shield,
            s.screen == Screen::Learn,
            Screen::Learn,
        ))
        .child(nav_tab(
            "EXAMS",
            PaperIconKind::Scroll,
            s.screen == Screen::Practice,
            Screen::Practice,
        ))
        .child(nav_tab(
            "ATLAS",
            PaperIconKind::Compass,
            s.screen == Screen::Atlas,
            Screen::Atlas,
        ))
        .child(nav_tab(
            "COMICS",
            PaperIconKind::Key,
            s.screen == Screen::Comics,
            Screen::Comics,
        ))
        .child(nav_tab(
            if s.ai_config.is_ready() {
                "TUTOR"
            } else {
                "AI TUTOR"
            },
            PaperIconKind::Lantern,
            s.screen == Screen::AiSettings,
            Screen::AiSettings,
        ));

    let right = row()
        .gap(12.0)
        .center_y()
        .child(
            text(format!(
                "{} / {}",
                s.progress.mastered_count(),
                s.bank.len()
            ))
            .font(italic_num(13.0, 500.0))
            .color(t.core.alpha(0.88)),
        )
        .child(
            el().key("lamp-toggle")
                .px(11.0)
                .py(6.0)
                .radius(4.0)
                .fill(t.teal_dark.alpha(0.45))
                .border(1.0, t.core.alpha(0.32))
                .paper_press()
                .on_press(|s: &mut AppState| {
                    s.dark_mode = !s.dark_mode;
                    s.persist();
                })
                .child(
                    text(if s.dark_mode { "DAYLIGHT" } else { "NIGHT" })
                        .font(small_caps(10.0))
                        .color(t.core),
                ),
        );

    el().w_full()
        .h(74.0)
        .child(torn_header_ribbon(t, 74.0))
        .child(
            row()
                .absolute(0.0, 0.0)
                .w_full()
                .h(62.0)
                // 92pt left padding cleanly clears macOS traffic lights (x=18..74) with breathing room!
                .pl(92.0)
                .pr(28.0)
                .justify_between()
                .center_y()
                .child(brand)
                .child(tabs)
                .child(right),
        )
}

fn handle_global_key(s: &mut AppState, key: &Key) -> bool {
    if matches!(key, Key::Escape) {
        if s.zoomed_comic.is_some() {
            s.zoomed_comic = None;
            return true;
        }
        if s.zoomed_mermaid.is_some() {
            s.zoomed_mermaid = None;
            return true;
        }
    }

    if s.screen != Screen::Study {
        return false;
    }

    match key {
        Key::Text(c) => match c.as_str() {
            "1" => {
                s.select_option(0);
                true
            }
            "2" => {
                s.select_option(1);
                true
            }
            "3" => {
                s.select_option(2);
                true
            }
            "4" => {
                s.select_option(3);
                true
            }
            "5" => {
                s.select_option(4);
                true
            }
            "f" | "F" => {
                s.toggle_flag_current();
                true
            }
            "c" | "C" => {
                if let Some(q) = s.current_question().cloned() {
                    if s.zoomed_comic.is_some() {
                        s.zoomed_comic = None;
                    } else {
                        let comic = comic_for_question(&q);
                        s.zoomed_comic = Some((
                            comic.title.to_string(),
                            comic.punchline.to_string(),
                            comic.art_key,
                        ));
                    }
                    true
                } else {
                    false
                }
            }
            "d" | "D" => {
                if let Some(q) = s.current_question().cloned() {
                    if s.zoomed_mermaid.is_some() {
                        s.zoomed_mermaid = None;
                    } else {
                        s.zoomed_mermaid = Some((q.diagram_title, q.diagram_mermaid));
                    }
                    true
                } else {
                    false
                }
            }
            _ => false,
        },
        Key::Enter => {
            if let Some(q) = s.current_question() {
                let id = q.id;
                let has_ans = s.answers.get(&id).is_some_and(|v| !v.is_empty());
                if s.mode != crate::model::SessionMode::TimedExam
                    && !s.revealed.contains(&id)
                    && has_ans
                {
                    s.reveal_current();
                } else if s.revealed.contains(&id) || s.mode == crate::model::SessionMode::TimedExam
                {
                    s.next_question();
                }
                true
            } else {
                false
            }
        }
        Key::Right => {
            s.next_question();
            true
        }
        Key::Left => {
            s.prev_question();
            true
        }
        _ => false,
    }
}

fn diagram_zoom_modal(
    title: &str,
    mermaid_src: &str,
    t: &WorkbenchTheme,
    k: &rune_kit::Kit,
) -> El {
    let md_style = MarkdownStyle::from_kit(k);
    let diagram_el = rune_kit::mermaid::render(mermaid_src, &md_style).unwrap_or_else(|| {
        text(mermaid_src.to_string())
            .font(serif(13.0, 400.0))
            .color(t.ink_muted)
    });

    let header = row()
        .w_full()
        .justify_between()
        .center_y()
        .pb(14.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], t.ink_rule)
        .child(
            text(title.to_string())
                .font(serif(19.0, 700.0).tracking(-0.2))
                .color(t.ink),
        )
        .child(paper_secondary_btn("CLOSE (ESC)", t, |s: &mut AppState| {
            s.zoomed_mermaid = None;
        }));

    let card = col()
        .key("diagram-zoom-card")
        .w(980.0)
        .max_w(1180.0)
        .h(680.0)
        .padding(26.0)
        .gap(18.0)
        .paper_card(t)
        .modal_card_transition()
        .child(header)
        .child(
            col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .items_center()
                .scroll(rune::ScrollSpec::default())
                .child(diagram_el),
        );

    el().key("diagram-zoom-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(crate::theme::srgb(0.07, 0.09, 0.12).alpha(0.64))
        .transition(Transition::opacity())
        .transition_motion(
            Curve::tween(0.18, Easing::EASE_OUT),
            Curve::tween(0.13, Easing::EASE_OUT),
        )
        .center()
        .child(card)
}

fn comic_zoom_modal(title: &str, punchline: &str, key: ArtKey, t: &WorkbenchTheme) -> El {
    let header = row()
        .w_full()
        .justify_between()
        .center_y()
        .pb(12.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], t.ink_rule)
        .child(
            text(title.to_string())
                .font(serif(19.0, 700.0).tracking(-0.2))
                .color(t.ink),
        )
        .child(paper_secondary_btn("CLOSE (ESC)", t, |s: &mut AppState| {
            s.zoomed_comic = None;
        }));

    let img = if key.is_wide_comic() {
        el().w(900.0)
            .h(506.0)
            .radius(5.0)
            .pixels_fit(art().get(key), SurfaceFit::Fit)
    } else {
        el().w(480.0)
            .h(480.0)
            .radius(5.0)
            .pixels_fit(art().get(key), SurfaceFit::Fit)
    };

    let card = col()
        .key("comic-zoom-card")
        .w(960.0)
        .max_w(1120.0)
        .padding(24.0)
        .gap(16.0)
        .paper_card(t)
        .modal_card_transition()
        .child(header)
        .child(col().w_full().items_center().child(img))
        .child(
            row()
                .w_full()
                .px(16.0)
                .py(11.0)
                .radius(4.0)
                .fill(t.teal_tint)
                .border(1.0, t.ink_rule)
                .child(
                    text(punchline.to_string())
                        .font(italic_num(14.0, 600.0).lh(20.0))
                        .color(t.ink)
                        .w_full()
                        .wrap(),
                ),
        );

    el().key("comic-zoom-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(crate::theme::srgb(0.07, 0.09, 0.12).alpha(0.66))
        .transition(Transition::opacity())
        .transition_motion(
            Curve::tween(0.18, Easing::EASE_OUT),
            Curve::tween(0.13, Easing::EASE_OUT),
        )
        .center()
        .on_press(|s: &mut AppState| s.zoomed_comic = None)
        .child(card)
}

pub fn paper_primary_btn(
    label: impl Into<String>,
    bg: Color,
    edge: Color,
    t: &WorkbenchTheme,
    disabled: bool,
    on_press: impl Fn(&mut AppState) + 'static,
) -> El {
    let mut b = el()
        .px(20.0)
        .py(11.0)
        .radius(4.0)
        .fill(if disabled { bg.alpha(0.38) } else { bg })
        .border(1.2, if disabled { t.ink_rule } else { t.ink_cut })
        .center()
        .child(
            text(label.into())
                .font(small_caps(11.5))
                .color(if disabled { t.core.alpha(0.65) } else { t.core }),
        );
    if !disabled {
        b = b
            .box_shadow(Shadow {
                x: 1.0,
                y: 1.0,
                blur: 0.0,
                spread: 0.0,
                color: t.core.alpha(0.35),
                inset: true,
            })
            .box_shadow(Shadow {
                x: 1.5,
                y: 2.5,
                blur: 0.0,
                spread: 0.0,
                color: edge,
                inset: false,
            })
            .box_shadow(Shadow {
                x: 2.0,
                y: 3.5,
                blur: 4.0,
                spread: 0.0,
                color: t.shadow_contact,
                inset: false,
            })
            .paper_press()
            .on_press(on_press);
    }
    b
}

pub fn paper_secondary_btn(
    label: impl Into<String>,
    t: &WorkbenchTheme,
    on_press: impl Fn(&mut AppState) + 'static,
) -> El {
    el().px(15.0)
        .py(9.5)
        .radius(4.0)
        .paper_card_nested(t)
        .hover_fill(t.card_hover)
        .paper_press()
        .center()
        .on_press(on_press)
        .child(text(label.into()).font(small_caps(11.0)).color(t.ink))
}

pub fn paper_stamp(label: impl Into<String>, fg: Color, bg: Color, t: &WorkbenchTheme) -> El {
    el().px(9.0)
        .py(3.5)
        .radius(3.0)
        .fill(bg)
        .border(1.0, t.ink_cut.alpha(0.45))
        .child(text(label.into()).font(small_caps(10.0)).color(fg))
}
