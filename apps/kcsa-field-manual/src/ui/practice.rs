use crate::model::KCSA_DOMAINS;
use crate::paper::{PaperIconKind, cut_paper_icon, neatline_rule};
use crate::state::AppState;
use crate::theme::{PaperExt, WorkbenchTheme, italic_num, serif, small_caps};
use crate::ui::{LayoutCtx, paper_primary_btn};
use rune::{El, ScrollSpec, col, el, row, text};
use rune_kit::Kit;

/// Papercraft Examination & Custom Practice Sheet.
pub fn view(s: &AppState, t: &WorkbenchTheme, _k: &Kit, ly: LayoutCtx) -> El {
    let compact = ly.is_compact();

    let heading = col()
        .w_full()
        .gap(4.0)
        .child(
            text("EXAMINATIONS & DRILLS")
                .font(small_caps(11.0))
                .color(t.terracotta),
        )
        .child(
            text("Mock Exams & Custom Practice")
                .font(serif(if compact { 22.0 } else { 28.0 }, 700.0).tracking(-0.4))
                .color(t.ink)
                .w_full()
                .wrap(),
        )
        .child(
            text("Simulate the official 90-minute KCSA exam, drill weak spots, or assemble a focused visual study set.")
                .font(serif(if compact { 13.5 } else { 14.5 }, 400.0).lh(20.5))
                .color(t.ink_muted)
                .w_full()
                .wrap(),
        );

    let exam_copy = row()
        .grow(1.0)
        .min_w(0.0)
        .gap(14.0)
        .center_y()
        .child(cut_paper_icon(
            PaperIconKind::Scroll,
            t.teal,
            t,
            if compact { 30.0 } else { 38.0 },
        ))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(4.0)
                .child(
                    text("OFFICIAL KCSA WEIGHTS · 90 MINUTES · 75% PASS")
                        .font(small_caps(9.5))
                        .color(t.teal)
                        .w_full()
                        .wrap(),
                )
                .child(
                    text("Full 60-Question KCSA Timed Exam")
                        .font(serif(if compact { 17.5 } else { 20.0 }, 700.0))
                        .color(t.ink)
                        .w_full()
                        .wrap(),
                )
                .child(
                    text("Samples proportionally across all six Linux Foundation domains with flag-for-review and a full post-exam breakdown.")
                        .font(serif(13.0, 400.0).lh(19.0))
                        .color(t.ink_muted)
                        .w_full()
                        .wrap(),
                ),
        );

    let exam_btn = paper_primary_btn(
        "BEGIN EXAM",
        t.teal,
        t.teal_dark,
        t,
        false,
        |s: &mut AppState| s.start_realistic_exam(),
    );

    let exam_sheet = if compact {
        col()
            .w_full()
            .padding(ly.card_pad())
            .gap(14.0)
            .paper_card(t)
            .fill(t.teal_tint)
            .child(exam_copy)
            .child(exam_btn.w_full())
    } else {
        row()
            .w_full()
            .padding(24.0)
            .gap(20.0)
            .paper_card(t)
            .fill(t.teal_tint)
            .justify_between()
            .center_y()
            .child(exam_copy)
            .child(exam_btn)
    };

    let weak_count = s
        .progress
        .stats
        .values()
        .filter(|st| st.attempts > 0 && !st.last_correct)
        .count();

    let drill_copy = row()
        .grow(1.0)
        .min_w(0.0)
        .gap(14.0)
        .center_y()
        .child(cut_paper_icon(
            PaperIconKind::Shield,
            t.terracotta,
            t,
            if compact { 28.0 } else { 32.0 },
        ))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(3.0)
                .child(
                    text("TARGETED REVISION")
                        .font(small_caps(10.0))
                        .color(t.terracotta),
                )
                .child(
                    text("Mistakes & Weak-Spot Drill")
                        .font(serif(if compact { 16.5 } else { 17.5 }, 700.0))
                        .color(t.ink)
                        .w_full()
                        .wrap(),
                )
                .child(
                    text(if weak_count > 0 {
                        format!(
                            "{weak_count} missed cards waiting for visual diagram and YAML diff review."
                        )
                    } else {
                        "Focuses on unseen and missed Kubernetes security scenarios first."
                            .to_string()
                    })
                    .font(serif(13.0, 400.0).lh(18.5))
                    .color(t.ink_muted)
                    .w_full()
                    .wrap(),
                ),
        );

    let drill_btn = paper_primary_btn(
        "START DRILL",
        t.terracotta,
        t.terracotta_dark,
        t,
        false,
        |s: &mut AppState| s.start_weak_spot_drill(),
    );

    let drill_sheet = if compact {
        col()
            .w_full()
            .padding(ly.card_pad())
            .gap(14.0)
            .paper_card(t)
            .child(drill_copy)
            .child(drill_btn.w_full())
    } else {
        row()
            .w_full()
            .padding(22.0)
            .gap(18.0)
            .paper_card(t)
            .justify_between()
            .center_y()
            .child(drill_copy)
            .child(drill_btn)
    };

    let mut domains_list = col().w_full().gap(9.0);
    for (idx, dom) in KCSA_DOMAINS.iter().enumerate() {
        let selected = s.selected_domains.contains(dom.name);
        let (color, _, tint) = t.unit_colors(idx);
        let count = s.bank.iter().filter(|q| q.domain == dom.name).count();
        let dom_name = dom.name;

        domains_list = domains_list.child(
            row()
                .key(format!("mix-dom-{idx}"))
                .w_full()
                .px(if compact { 12.0 } else { 16.0 })
                .py(11.0)
                .gap(12.0)
                .center_y()
                .paper_card_nested(t)
                .fill(if selected { tint } else { t.card })
                .hover_fill(if selected { tint } else { t.card_hover })
                .paper_tile_press()
                .on_press(move |s: &mut AppState| s.toggle_domain(dom_name))
                .child(
                    el().size(20.0, 20.0)
                        .radius(3.0)
                        .fill(if selected { color } else { t.page })
                        .border(1.1, t.ink_cut)
                        .center()
                        .child(
                            text(if selected { "✓" } else { "" })
                                .font(serif(12.0, 700.0))
                                .color(t.core),
                        ),
                )
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(
                            text(dom.name)
                                .font(serif(14.0, 700.0))
                                .color(t.ink)
                                .w_full()
                                .wrap(),
                        )
                        .child(
                            text(dom.description)
                                .font(serif(12.5, 400.0))
                                .color(t.ink_muted)
                                .w_full()
                                .wrap(),
                        ),
                )
                .child(
                    text(format!("{count} Qs · {}%", dom.exam_weight_pct))
                        .font(italic_num(12.0, 600.0))
                        .color(if selected { color } else { t.ink_muted }),
                ),
        );
    }

    let mut len_row = row().gap(6.0).center_y().flex_wrap();
    for c in [5usize, 10, 15, 25, 40] {
        let active = s.study_count == c;
        len_row = len_row.child(
            el().key(format!("mix-cnt-{c}"))
                .px(11.0)
                .py(5.5)
                .paper_card_nested(t)
                .fill(if active { t.terracotta } else { t.card })
                .paper_press()
                .on_press(move |s: &mut AppState| s.study_count = c)
                .child(
                    text(format!("{c}"))
                        .font(italic_num(12.5, 700.0))
                        .color(if active { t.core } else { t.ink }),
                ),
        );
    }

    let deck_title = col()
        .gap(2.0)
        .child(
            text("CUSTOM STUDY DECK")
                .font(small_caps(10.5))
                .color(t.ink_muted),
        )
        .child(
            text("Choose Domains & Deck Size")
                .font(serif(if compact { 16.5 } else { 18.0 }, 700.0))
                .color(t.ink),
        );

    let deck_header = if compact {
        col().w_full().gap(10.0).child(deck_title).child(len_row)
    } else {
        row()
            .w_full()
            .justify_between()
            .center_y()
            .child(deck_title)
            .child(len_row)
    };

    let custom_sheet = col()
        .w_full()
        .padding(ly.card_pad())
        .gap(16.0)
        .paper_card(t)
        .child(deck_header)
        .child(neatline_rule(t))
        .child(domains_list)
        .child(
            row()
                .w_full()
                .justify_end()
                .pt(4.0)
                .child(paper_primary_btn(
                    format!("STUDY {} CARDS", s.study_count),
                    t.sage,
                    t.sage_dark,
                    t,
                    false,
                    |s: &mut AppState| s.start_visual_study(None),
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
        .child(
            col()
                .w_full()
                .max_w(860.0)
                .gap(20.0)
                .child(heading)
                .child(exam_sheet)
                .child(drill_sheet)
                .child(custom_sheet),
        )
}
