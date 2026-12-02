use crate::art::art;
use crate::model::{KCSA_DOMAINS, KCSA_PASSING_SCORE};
use crate::paper::{neatline_rule, torn_header_ribbon};
use crate::state::{AppState, Screen};
use crate::theme::{PaperExt, WorkbenchTheme, italic_num, serif, small_caps};
use crate::ui::{LayoutCtx, paper_primary_btn, paper_secondary_btn, paper_stamp};
use rune::{El, ScrollSpec, SurfaceFit, col, el, row, text};
use rune_kit::Kit;
use std::collections::BTreeMap;

pub fn review_flagged_view(s: &AppState, t: &WorkbenchTheme, _k: &Kit, ly: LayoutCtx) -> El {
    let compact = ly.is_compact();
    let flagged_items: Vec<(usize, &crate::model::Question)> = s
        .session_questions
        .iter()
        .enumerate()
        .filter(|(_, q)| s.flagged.contains(&q.id))
        .collect();

    let mut list = col().w_full().gap(10.0);
    for (idx, q) in &flagged_items {
        let idx_val = *idx;
        let answered = s.answers.get(&q.id).is_some_and(|v| !v.is_empty());
        list = list.child(
            row()
                .key(format!("flag-row-{}", q.id))
                .w_full()
                .padding(if compact { 12.0 } else { 16.0 })
                .gap(12.0)
                .center_y()
                .paper_card_nested(t)
                .hover_fill(t.card_hover)
                .paper_tile_press()
                .on_press(move |s: &mut AppState| {
                    s.current_idx = idx_val;
                    s.screen = Screen::Study;
                })
                .child(paper_stamp(
                    format!("Q{}", idx_val + 1),
                    t.ochre_dark,
                    t.ochre_tint,
                    t,
                ))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(3.0)
                        .child(
                            text(q.question.clone())
                                .font(serif(14.0, 700.0).lh(19.5))
                                .color(t.ink)
                                .w_full()
                                .wrap(),
                        )
                        .child(
                            text(format!("{} · {}", q.domain, q.subdomain))
                                .font(italic_num(12.0, 400.0))
                                .color(t.ink_muted)
                                .w_full()
                                .wrap(),
                        ),
                )
                .child(paper_stamp(
                    if answered { "ANSWERED" } else { "UNANSWERED" },
                    if answered { t.sage } else { t.rose },
                    if answered { t.sage_tint } else { t.rose_tint },
                    t,
                )),
        );
    }

    let hdr_title = col()
        .gap(3.0)
        .child(
            text("EXAMINATION REVIEW")
                .font(small_caps(10.5))
                .color(t.terracotta),
        )
        .child(
            text(format!("Flagged Cards ({})", flagged_items.len()))
                .font(serif(if compact { 19.0 } else { 23.0 }, 700.0))
                .color(t.ink),
        );

    let hdr_actions = row()
        .gap(8.0)
        .child(paper_secondary_btn(
            "BACK TO EXAM",
            t,
            |s: &mut AppState| s.screen = Screen::Study,
        ))
        .child(paper_primary_btn(
            "SUBMIT EXAM",
            t.terracotta,
            t.terracotta_dark,
            t,
            false,
            |s: &mut AppState| s.finalize_exam(),
        ));

    let hdr = if compact {
        col().w_full().gap(12.0).child(hdr_title).child(hdr_actions)
    } else {
        row()
            .w_full()
            .justify_between()
            .center_y()
            .child(hdr_title)
            .child(hdr_actions)
    };

    col()
        .w_full()
        .h_full()
        .fill(t.page)
        .child(torn_header_ribbon(t, 44.0))
        .child(
            col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .px(ly.page_px())
                .py(20.0)
                .items_center()
                .child(
                    col()
                        .w_full()
                        .max_w(860.0)
                        .h_full()
                        .padding(ly.card_pad())
                        .gap(16.0)
                        .paper_card(t)
                        .child(hdr)
                        .child(neatline_rule(t))
                        .child(
                            col()
                                .w_full()
                                .grow(1.0)
                                .min_h(0.0)
                                .scroll(ScrollSpec::default())
                                .child(list),
                        ),
                ),
        )
}

pub fn results_view(s: &AppState, t: &WorkbenchTheme, _k: &Kit, ly: LayoutCtx) -> El {
    let compact = ly.is_compact();
    let (correct, total, pct) = s.session_score();
    let passed = pct >= KCSA_PASSING_SCORE;

    let mut dom_scores: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for q in &s.session_questions {
        let ans = s.answers.get(&q.id).map(|v| v.as_slice()).unwrap_or(&[]);
        let entry = dom_scores.entry(q.domain.clone()).or_insert((0, 0));
        if q.is_correct(ans) {
            entry.0 += 1;
        }
        entry.1 += 1;
    }

    let (tint, accent, accent_dark) = if passed {
        (t.sage_tint, t.sage, t.sage_dark)
    } else {
        (t.rose_tint, t.rose, t.rose_dark)
    };

    let summary_info = row()
        .grow(1.0)
        .min_w(0.0)
        .gap(if compact { 12.0 } else { 18.0 })
        .center_y()
        .child(
            el().size(if compact { 60.0 } else { 84.0 }, if compact { 60.0 } else { 84.0 })
                .radius(5.0)
                .border(1.2, t.ink_cut)
                .pixels_fit(
                    if passed {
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
                .gap(5.0)
                .child(
                    text(if passed {
                        "PASSING SCORE REACHED · 75% BENCHMARK"
                    } else {
                        "BELOW 75% KCSA BENCHMARK · REVIEW MISSED CARDS"
                    })
                    .font(small_caps(9.5))
                    .color(accent)
                    .w_full()
                    .wrap(),
                )
                .child(
                    text(format!("{pct:.0}%  —  {correct} of {total} correct"))
                        .font(italic_num(if compact { 21.0 } else { 28.0 }, 700.0))
                        .color(t.ink)
                        .w_full()
                        .wrap(),
                )
                .child(
                    text(if passed {
                        "Kube-Kat approves! Inspect any missed diagrams below to lock in 100%."
                    } else {
                        "Laptop's smoking a little — open any missed card below to inspect its diagram & YAML diff!"
                    })
                    .font(serif(13.5, 400.0).lh(19.5))
                    .color(t.ink_body)
                    .w_full()
                    .wrap(),
                ),
        );

    let summary_actions = row()
        .gap(10.0)
        .child(if correct < total {
            paper_primary_btn(
                "DRILL MISSED",
                accent,
                accent_dark,
                t,
                false,
                |s: &mut AppState| s.drill_missed_from_results(),
            )
        } else {
            el()
        })
        .child(paper_secondary_btn("INDEX", t, |s: &mut AppState| {
            s.screen = Screen::Learn;
        }));

    let summary_sheet = if compact {
        col()
            .w_full()
            .padding(ly.card_pad())
            .gap(14.0)
            .paper_card(t)
            .fill(tint)
            .child(summary_info)
            .child(summary_actions)
    } else {
        row()
            .w_full()
            .padding(24.0)
            .gap(20.0)
            .paper_card(t)
            .fill(tint)
            .justify_between()
            .center_y()
            .child(summary_info)
            .child(summary_actions)
    };

    let mut dom_rows = col().w_full().gap(10.0);
    for (idx, dom) in KCSA_DOMAINS.iter().enumerate() {
        if let Some(&(c, tot)) = dom_scores.get(dom.name) {
            let (color, _, _) = t.unit_colors(idx);
            let dpct = (c as f32 / tot.max(1) as f32) * 100.0;
            let bar = el()
                .w_full()
                .h(7.0)
                .radius(2.0)
                .fill(t.page)
                .border(0.75, t.ink_rule)
                .child(
                    el().w_frac((dpct / 100.0).clamp(0.04, 1.0))
                        .h_full()
                        .radius(2.0)
                        .fill(color),
                );
            let score_txt = text(format!("{dpct:.0}% ({c}/{tot})"))
                .font(italic_num(13.0, 700.0))
                .color(if dpct >= KCSA_PASSING_SCORE {
                    t.sage
                } else {
                    t.rose
                });

            dom_rows = dom_rows.child(if compact {
                col()
                    .w_full()
                    .px(14.0)
                    .py(11.0)
                    .gap(8.0)
                    .paper_card_nested(t)
                    .child(
                        row()
                            .w_full()
                            .justify_between()
                            .gap(8.0)
                            .child(
                                text(dom.name)
                                    .font(serif(13.5, 700.0))
                                    .color(t.ink)
                                    .grow(1.0)
                                    .min_w(0.0)
                                    .wrap(),
                            )
                            .child(score_txt),
                    )
                    .child(bar)
            } else {
                row()
                    .w_full()
                    .px(16.0)
                    .py(12.0)
                    .gap(14.0)
                    .center_y()
                    .paper_card_nested(t)
                    .child(
                        text(dom.name)
                            .font(serif(14.0, 700.0))
                            .color(t.ink)
                            .w(260.0),
                    )
                    .child(bar.grow(1.0))
                    .child(score_txt)
            });
        }
    }

    let mut review_col = col().w_full().gap(12.0);
    for (idx, q) in s.session_questions.iter().enumerate() {
        let ans = s.answers.get(&q.id).map(|v| v.as_slice()).unwrap_or(&[]);
        let ok = q.is_correct(ans);
        let idx_val = idx;
        review_col = review_col.child(
            col()
                .key(format!("res-q-{}", q.id))
                .w_full()
                .padding(if compact { 14.0 } else { 18.0 })
                .gap(8.0)
                .paper_card_nested(t)
                .fill(if ok { t.card } else { t.rose_tint.alpha(0.55) })
                .child(
                    row()
                        .w_full()
                        .gap(8.0)
                        .justify_between()
                        .center_y()
                        .flex_wrap()
                        .child(
                            row()
                                .gap(8.0)
                                .center_y()
                                .flex_wrap()
                                .child(paper_stamp(
                                    if ok { "CORRECT" } else { "MISSED" },
                                    if ok { t.sage } else { t.rose },
                                    if ok { t.sage_tint } else { t.rose_tint },
                                    t,
                                ))
                                .child(paper_stamp(&q.subdomain, t.ink_muted, t.page, t)),
                        )
                        .child(paper_secondary_btn(
                            "OPEN DIAGRAM ↗",
                            t,
                            move |s: &mut AppState| {
                                s.current_idx = idx_val;
                                s.screen = Screen::Study;
                            },
                        )),
                )
                .child(
                    text(q.question.clone())
                        .font(serif(14.5, 700.0).lh(20.5))
                        .color(t.ink)
                        .w_full()
                        .wrap(),
                )
                .child(
                    text(q.explanation.clone())
                        .font(serif(13.0, 400.0).lh(19.0))
                        .color(t.ink_muted)
                        .w_full()
                        .wrap(),
                ),
        );
    }

    col()
        .w_full()
        .h_full()
        .fill(t.page)
        .child(torn_header_ribbon(t, 44.0 + ly.safe_top()))
        .child(
            col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .pl(ly.page_px() + ly.safe_left())
                .pr(ly.page_px() + ly.safe_right())
                .pt(22.0)
                .pb(24.0 + ly.safe_bottom())
                .items_center()
                .scroll(ScrollSpec::default())
                .child(
                    col()
                        .w_full()
                        .max_w(880.0)
                        .gap(20.0)
                        .child(summary_sheet)
                        .child(
                            col()
                                .w_full()
                                .padding(ly.card_pad())
                                .gap(12.0)
                                .paper_card(t)
                                .child(
                                    text("DOMAIN BREAKDOWN")
                                        .font(small_caps(10.5))
                                        .color(t.ink_muted),
                                )
                                .child(neatline_rule(t))
                                .child(dom_rows),
                        )
                        .child(
                            col()
                                .w_full()
                                .padding(ly.card_pad())
                                .gap(12.0)
                                .paper_card(t)
                                .child(
                                    text("CARD-BY-CARD REVIEW")
                                        .font(small_caps(10.5))
                                        .color(t.ink_muted),
                                )
                                .child(neatline_rule(t))
                                .child(review_col),
                        ),
                ),
        )
}
