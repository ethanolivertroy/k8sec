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
use rune::{
    Color, Curve, Cx, Easing, El, Key, KeyEvent, Shadow, SurfaceFit, Transition, Tx, col, el, row,
    text,
};
use rune_kit::markdown::MarkdownStyle;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Breakpoint {
    /// Narrow split-pane / mobile (< 720pt)
    Compact,
    /// Medium laptop split / tablet (720..1080pt)
    Medium,
    /// Full desktop (>= 1080pt)
    Wide,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutCtx {
    pub bp: Breakpoint,
    pub width: f32,
    pub height: f32,
    /// Safe left clearance for macOS traffic lights (~88pt on macOS, 0pt on web/Linux/Windows).
    pub chrome_leading: f32,
    /// Browser / mobile safe-area insets: `[top, right, bottom, left]` (0 on desktop).
    pub safe_area: [f32; 4],
}

impl LayoutCtx {
    pub fn is_compact(self) -> bool {
        self.bp == Breakpoint::Compact
    }

    pub fn is_wide(self) -> bool {
        self.bp == Breakpoint::Wide
    }

    pub fn safe_top(self) -> f32 {
        self.safe_area[0]
    }

    pub fn safe_right(self) -> f32 {
        self.safe_area[1]
    }

    pub fn safe_bottom(self) -> f32 {
        self.safe_area[2]
    }

    pub fn safe_left(self) -> f32 {
        self.safe_area[3]
    }

    pub fn page_px(self) -> f32 {
        match self.bp {
            Breakpoint::Compact => 16.0,
            Breakpoint::Medium => 24.0,
            Breakpoint::Wide => 38.0,
        }
    }

    pub fn card_pad(self) -> f32 {
        match self.bp {
            Breakpoint::Compact => 16.0,
            Breakpoint::Medium => 20.0,
            Breakpoint::Wide => 26.0,
        }
    }

    pub fn header_leading(self) -> f32 {
        let base = match self.bp {
            Breakpoint::Compact => 14.0,
            Breakpoint::Medium => 20.0,
            Breakpoint::Wide => 26.0,
        } + self.safe_left();
        if self.chrome_leading > 1.0 {
            (self.chrome_leading + 14.0).max(base)
        } else {
            base
        }
    }

    pub fn header_trailing(self) -> f32 {
        (if self.is_compact() { 14.0 } else { 24.0 }) + self.safe_right()
    }
}

fn bucket_dim(v: f32) -> f32 {
    ((v / 32.0).round() * 32.0).max(320.0)
}

fn compute_layout(cx: &Cx<AppState>) -> LayoutCtx {
    let (w, h) = cx
        .layout_with("kcsa-root", |r| (bucket_dim(r[2]), bucket_dim(r[3])))
        .unwrap_or((1360.0, 860.0));
    let bp = if w < 720.0 {
        Breakpoint::Compact
    } else if w < 1080.0 {
        Breakpoint::Medium
    } else {
        Breakpoint::Wide
    };
    let chrome_leading = cx.chrome_insets().leading;
    let safe_area = cx.safe_area();
    LayoutCtx {
        bp,
        width: w,
        height: h,
        chrome_leading,
        safe_area,
    }
}

pub fn root_view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let t = WorkbenchTheme::new(s.dark_mode);
    let k = t.kit();
    let ly = compute_layout(cx);

    let in_focus_session = matches!(
        s.screen,
        Screen::Study | Screen::ReviewFlagged | Screen::Results
    );

    let main_view = if in_focus_session {
        let stage = match s.screen {
            Screen::Study => study::view(s, &t, &k, ly)
                .key("stage-study")
                .focus_stage_transition(),
            Screen::ReviewFlagged => exam_flows::review_flagged_view(s, &t, &k, ly)
                .key("stage-review")
                .page_transition(),
            Screen::Results => exam_flows::results_view(s, &t, &k, ly)
                .key("stage-results")
                .page_transition(),
            _ => dashboard::view(s, &t, &k, ly),
        };
        el().key("shell-focus")
            .w_full()
            .h_full()
            .focus_stage_transition()
            .child(stage)
    } else {
        let content = match s.screen {
            Screen::Learn => dashboard::view(s, &t, &k, ly)
                .key("page-learn")
                .page_transition(),
            Screen::Practice => practice::view(s, &t, &k, ly)
                .key("page-practice")
                .page_transition(),
            Screen::Atlas => atlas_view::view(s, &t, &k, ly)
                .key("page-atlas")
                .page_transition(),
            Screen::Comics => comics_view::view(s, &t, &k, ly)
                .key("page-comics")
                .page_transition(),
            Screen::AiSettings => ai_settings::view(s, &t, &k, ly)
                .key("page-ai")
                .page_transition(),
            _ => dashboard::view(s, &t, &k, ly)
                .key("page-learn")
                .page_transition(),
        };

        #[allow(unused_mut)]
        let mut shell = col()
            .key("shell-tabs")
            .w_full()
            .h_full()
            .focus_stage_transition()
            .child(paper_top_header(s, &t, ly));

        #[cfg(not(target_arch = "wasm32"))]
        if let Some(banner) = desktop_update_banner(s, &t, ly) {
            shell = shell.child(banner);
        }

        shell.child(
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
        .child(main_view.grow(1.0).min_h(0.0));

    if let Some((title, src)) = &s.zoomed_mermaid {
        root = root.child(diagram_zoom_modal(title, src, &t, &k, ly));
    }

    if let Some((title, punchline, key)) = &s.zoomed_comic {
        root = root.child(comic_zoom_modal(title, punchline, *key, &t, ly));
    }

    root
}

/// Top torn sea-teal paper ribbon that adapts smoothly across Wide, Medium, and Compact widths.
fn paper_top_header(s: &AppState, t: &WorkbenchTheme, ly: LayoutCtx) -> El {
    let compact = ly.is_compact();
    let medium = ly.bp == Breakpoint::Medium;

    let nav_tab = |label: &'static str, icon: PaperIconKind, active: bool, target: Screen| -> El {
        let mut r = row()
            .key(format!("ptab-{label}"))
            .px(if compact {
                8.0
            } else if medium {
                9.5
            } else {
                12.0
            })
            .py(if compact { 5.5 } else { 6.5 })
            .gap(if compact { 4.5 } else { 6.5 })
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
            .on_press(move |s: &mut AppState| s.screen = target);

        if !compact {
            r = r.child(cut_paper_icon(
                icon,
                if active { t.terracotta } else { t.ochre },
                t,
                15.0,
            ));
        }

        r.child(
            text(label)
                .font(small_caps(if compact { 9.5 } else { 10.5 }))
                .color(if active { t.ink } else { t.core }),
        )
    };

    let brand = if medium {
        row()
            .gap(8.0)
            .center_y()
            .on_press(|s: &mut AppState| s.screen = Screen::Learn)
            .child(cut_paper_icon(PaperIconKind::Helm, t.terracotta, t, 24.0))
            .child(
                text("Kube-Kats")
                    .font(serif(16.0, 700.0).tracking(-0.2))
                    .color(t.core),
            )
    } else {
        row()
            .gap(9.0)
            .center_y()
            .on_press(|s: &mut AppState| s.screen = Screen::Learn)
            .child(cut_paper_icon(PaperIconKind::Helm, t.terracotta, t, 24.0))
            .child(
                col()
                    .gap(0.0)
                    .child(
                        text("Kube-Kats Field Manual")
                            .font(serif(if compact { 14.5 } else { 16.0 }, 700.0).tracking(-0.2))
                            .color(t.core),
                    )
                    .child(
                        text("VISUAL K8S SECURITY")
                            .font(small_caps(8.5))
                            .color(t.core.alpha(0.78)),
                    ),
            )
    };

    let tabs = row()
        .gap(if compact { 5.0 } else { 6.5 })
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
            "GUIDES",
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
            if compact {
                "AI"
            } else if cfg!(not(target_arch = "wasm32")) && s.ai_config.is_ready() {
                "TUTOR"
            } else {
                "AI TUTOR"
            },
            PaperIconKind::Lantern,
            s.screen == Screen::AiSettings,
            Screen::AiSettings,
        ));

    let right = row()
        .gap(if compact { 8.0 } else { 12.0 })
        .center_y()
        .child(
            text(format!(
                "{} / {}",
                s.progress.mastered_count(),
                s.bank.len()
            ))
            .font(italic_num(if compact { 12.0 } else { 13.0 }, 500.0))
            .color(t.core.alpha(0.88)),
        )
        .child(
            el().key("lamp-toggle")
                .px(if compact { 9.0 } else { 11.0 })
                .py(5.5)
                .radius(4.0)
                .fill(t.teal_dark.alpha(0.45))
                .border(1.0, t.core.alpha(0.32))
                .paper_press()
                .on_press(|s: &mut AppState| {
                    s.dark_mode = !s.dark_mode;
                    s.persist();
                })
                .child(
                    text(if s.dark_mode {
                        if compact { "DAY" } else { "DAYLIGHT" }
                    } else {
                        "NIGHT"
                    })
                    .font(small_caps(9.5))
                    .color(t.core),
                ),
        );

    let leading = ly.header_leading();
    let trailing = ly.header_trailing();
    let safe_top = ly.safe_top();

    if compact {
        // Two-tier torn ribbon so brand, stats, theme toggle, and all 5 nav tabs fit cleanly even at 390–719px!
        let total_h = 106.0 + safe_top;
        el().w_full()
            .h(total_h)
            .child(torn_header_ribbon(t, total_h))
            .child(
                col()
                    .absolute(0.0, safe_top)
                    .w_full()
                    .h(94.0)
                    .pt(8.0)
                    .gap(8.0)
                    .child(
                        row()
                            .w_full()
                            .pl(leading)
                            .pr(trailing)
                            .justify_between()
                            .center_y()
                            .child(brand)
                            .child(right),
                    )
                    .child(
                        row()
                            .w_full()
                            .pl(12.0 + ly.safe_left())
                            .pr(12.0 + ly.safe_right())
                            .justify_center()
                            .center_y()
                            .child(tabs),
                    ),
            )
    } else {
        let total_h = 74.0 + safe_top;
        el().w_full()
            .h(total_h)
            .child(torn_header_ribbon(t, total_h))
            .child(
                row()
                    .absolute(0.0, safe_top)
                    .w_full()
                    .h(62.0)
                    .pl(leading)
                    .pr(trailing)
                    .justify_between()
                    .center_y()
                    .child(brand)
                    .child(tabs)
                    .child(right),
            )
    }
}

/// Non-intrusive desktop update banner shown beneath the torn header ribbon when a newer release
/// is available, installing, ready to restart, or failed during an explicit update attempt.
#[cfg(not(target_arch = "wasm32"))]
fn desktop_update_banner(s: &AppState, t: &WorkbenchTheme, ly: LayoutCtx) -> Option<El> {
    use crate::updater::{CURRENT_VERSION, UpdateStatus};

    if !s.update_status.should_show_banner() {
        return None;
    }

    let compact = ly.is_compact();
    let (bg, border, stamp_text, stamp_fg, headline, detail, actions) = match &s.update_status {
        UpdateStatus::Available { release, .. } => {
            let mut btns = row().gap(8.0).center_y().flex_wrap();
            if release.can_self_update() {
                btns = btns.child(paper_primary_btn(
                    "UPDATE NOW",
                    t.terracotta,
                    t.terracotta_dark,
                    t,
                    false,
                    |s: &mut AppState| s.install_available_update(),
                ));
            } else {
                btns = btns.child(paper_primary_btn(
                    "DOWNLOAD",
                    t.terracotta,
                    t.terracotta_dark,
                    t,
                    false,
                    |s: &mut AppState| s.open_update_download_url(),
                ));
            }
            btns = btns
                .child(paper_secondary_btn(
                    if compact { "NOTES" } else { "RELEASE NOTES" },
                    t,
                    |s: &mut AppState| s.open_update_release_page(),
                ))
                .child(paper_secondary_btn("DISMISS", t, |s: &mut AppState| {
                    s.dismiss_update_banner();
                }));

            (
                t.ochre_tint,
                t.ochre,
                format!("UPDATE v{}", release.version),
                t.ochre_dark,
                format!(
                    "Kube-Kats v{} is available (you're on v{}).",
                    release.version, CURRENT_VERSION
                ),
                release.notes_preview.clone(),
                btns,
            )
        }
        UpdateStatus::Installing { release, stage } => (
            t.teal_tint,
            t.teal,
            "UPDATING".to_string(),
            t.teal,
            format!("Updating Kube-Kats to v{} — {}…", release.version, stage),
            Some("Your study progress and AI settings are preserved safely.".to_string()),
            row(),
        ),
        UpdateStatus::Installed {
            version,
            relaunch_target,
            ..
        } => {
            let mut btns = row().gap(8.0).center_y().flex_wrap();
            if relaunch_target.is_some() {
                btns = btns.child(paper_primary_btn(
                    "RESTART NOW",
                    t.sage,
                    t.sage_dark,
                    t,
                    false,
                    |s: &mut AppState| s.restart_to_apply_update(),
                ));
            }
            btns = btns.child(paper_secondary_btn("LATER", t, |s: &mut AppState| {
                s.dismiss_update_banner();
            }));

            (
                t.sage_tint,
                t.sage,
                format!("v{version} READY"),
                t.sage,
                format!("Updated to v{version}. Restart Kube-Kats to launch the new version."),
                None,
                btns,
            )
        }
        UpdateStatus::Error {
            message, release, ..
        } => {
            let mut btns = row().gap(8.0).center_y().flex_wrap();
            if release.as_ref().is_some_and(|r| r.can_self_update()) {
                btns = btns.child(paper_secondary_btn("RETRY", t, |s: &mut AppState| {
                    s.install_available_update();
                }));
            }
            btns = btns
                .child(paper_secondary_btn(
                    if compact { "RELEASES" } else { "OPEN DOWNLOAD PAGE" },
                    t,
                    |s: &mut AppState| s.open_update_download_url(),
                ))
                .child(paper_secondary_btn("DISMISS", t, |s: &mut AppState| {
                    s.dismiss_update_banner();
                }));

            (
                t.rose_tint,
                t.rose,
                "UPDATE ERROR".to_string(),
                t.rose,
                message.clone(),
                None,
                btns,
            )
        }
        _ => return None,
    };

    let mut msg_col = col()
        .grow(1.0)
        .min_w(180.0)
        .gap(2.0)
        .child(
            text(headline)
                .font(serif(if compact { 12.5 } else { 13.5 }, 600.0).lh(18.0))
                .color(t.ink)
                .w_full()
                .wrap(),
        );

    if let Some(sub) = detail {
        msg_col = msg_col.child(
            text(sub)
                .font(italic_num(11.5, 400.0).lh(16.0))
                .color(t.ink_muted)
                .w_full()
                .wrap(),
        );
    }

    let inner = row()
        .key("desktop-update-banner")
        .w_full()
        .px(if compact { 12.0 } else { 16.0 })
        .py(9.0)
        .gap(12.0)
        .radius(4.0)
        .fill(bg)
        .border(1.1, border)
        .justify_between()
        .center_y()
        .flex_wrap()
        .child(
            row()
                .grow(1.0)
                .min_w(200.0)
                .gap(10.0)
                .center_y()
                .flex_wrap()
                .child(paper_stamp(stamp_text, stamp_fg, t.card, t))
                .child(msg_col),
        )
        .child(actions);

    Some(
        el().w_full()
            .pl(ly.page_px() + ly.safe_left())
            .pr(ly.page_px() + ly.safe_right())
            .pt(10.0)
            .child(inner),
    )
}

/// Window-level keyboard handler registered on `AppSpec::on_key` (works on Desktop + Web without needing element focus).
pub fn handle_window_key(s: &mut AppState, ke: &KeyEvent, _tx: &mut Tx) -> bool {
    handle_global_key(s, &ke.key)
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
    ly: LayoutCtx,
) -> El {
    let md_style = MarkdownStyle::from_kit(k);
    let diagram_el = rune_kit::mermaid::render(mermaid_src, &md_style).unwrap_or_else(|| {
        text(mermaid_src.to_string())
            .font(serif(13.0, 400.0))
            .color(t.ink_muted)
    });

    let modal_w = (ly.width - 36.0).clamp(300.0, 1120.0);
    let modal_h = (ly.height - 44.0).clamp(400.0, 820.0);

    let header = row()
        .w_full()
        .gap(12.0)
        .justify_between()
        .center_y()
        .pb(12.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], t.ink_rule)
        .child(
            text(title.to_string())
                .font(serif(if ly.is_compact() { 15.5 } else { 19.0 }, 700.0).tracking(-0.2))
                .color(t.ink)
                .grow(1.0)
                .min_w(0.0)
                .wrap(),
        )
        .child(paper_secondary_btn("CLOSE (ESC)", t, |s: &mut AppState| {
            s.zoomed_mermaid = None;
        }));

    let card = col()
        .key("diagram-zoom-card")
        .w(modal_w)
        .h(modal_h)
        .padding(if ly.is_compact() { 16.0 } else { 24.0 })
        .gap(14.0)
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

fn comic_zoom_modal(
    title: &str,
    punchline: &str,
    key: ArtKey,
    t: &WorkbenchTheme,
    ly: LayoutCtx,
) -> El {
    let modal_w = (ly.width - 36.0).clamp(300.0, 1020.0);
    let pad = if ly.is_compact() { 14.0 } else { 24.0 };
    let inner_w = (modal_w - pad * 2.0).max(240.0);
    let max_img_h = (ly.height - 210.0).max(200.0);

    let header = row()
        .w_full()
        .gap(12.0)
        .justify_between()
        .center_y()
        .pb(12.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], t.ink_rule)
        .child(
            text(title.to_string())
                .font(serif(if ly.is_compact() { 15.5 } else { 19.0 }, 700.0).tracking(-0.2))
                .color(t.ink)
                .grow(1.0)
                .min_w(0.0)
                .wrap(),
        )
        .child(paper_secondary_btn("CLOSE (ESC)", t, |s: &mut AppState| {
            s.zoomed_comic = None;
        }));

    let img = if key.is_wide_comic() {
        let w = inner_w.min(max_img_h * (16.0 / 9.0)).min(900.0);
        let h = w * (9.0 / 16.0);
        el().w(w)
            .h(h)
            .radius(5.0)
            .pixels_fit(art().get(key), SurfaceFit::Fit)
    } else {
        let side = inner_w.min(max_img_h).min(460.0);
        el().w(side)
            .h(side)
            .radius(5.0)
            .pixels_fit(art().get(key), SurfaceFit::Fit)
    };

    let card = col()
        .key("comic-zoom-card")
        .w(modal_w)
        .padding(pad)
        .gap(14.0)
        .paper_card(t)
        .modal_card_transition()
        .child(header)
        .child(col().w_full().items_center().child(img))
        .child(
            row()
                .w_full()
                .px(14.0)
                .py(10.0)
                .radius(4.0)
                .fill(t.teal_tint)
                .border(1.0, t.ink_rule)
                .child(
                    text(punchline.to_string())
                        .font(italic_num(13.5, 600.0).lh(19.5))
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
        .px(18.0)
        .py(10.0)
        .radius(4.0)
        .fill(if disabled { bg.alpha(0.38) } else { bg })
        .border(1.2, if disabled { t.ink_rule } else { t.ink_cut })
        .center()
        .child(
            text(label.into())
                .font(small_caps(11.0))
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
    el().px(13.0)
        .py(9.0)
        .radius(4.0)
        .paper_card_nested(t)
        .hover_fill(t.card_hover)
        .paper_press()
        .center()
        .on_press(on_press)
        .child(text(label.into()).font(small_caps(10.5)).color(t.ink))
}

pub fn paper_stamp(label: impl Into<String>, fg: Color, bg: Color, t: &WorkbenchTheme) -> El {
    el().px(9.0)
        .py(3.5)
        .radius(3.0)
        .fill(bg)
        .border(1.0, t.ink_cut.alpha(0.45))
        .child(text(label.into()).font(small_caps(10.0)).color(fg))
}
