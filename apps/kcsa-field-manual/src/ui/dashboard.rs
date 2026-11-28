use crate::art::art;
use crate::memes::{domain_meme_tip, mascot_greeting};
use crate::model::{KCSA_DOMAINS, KCSA_PASSING_SCORE};
use crate::paper::{PaperIconKind, cut_paper_icon, neatline_rule};
use crate::state::{AppState, Screen};
use crate::theme::{PaperExt, WorkbenchTheme, italic_num, serif, small_caps};
use crate::ui::{paper_primary_btn, paper_secondary_btn};
use rune::{El, ScrollSpec, SurfaceFit, col, el, row, text};
use rune_kit::Kit;
use std::collections::BTreeMap;

fn domain_guidebook_id(domain: &str) -> &'static str {
    match domain {
        "Cloud Native Security" => "four-cs",
        "Kubernetes Cluster Component Security" => "control-plane",
        "Kubernetes Security Fundamentals" => "api-pipeline",
        "Kubernetes Threat Model" => "threat-model",
        "Platform Security" => "network-security",
        "Compliance and Security Frameworks" => "supply-chain",
        _ => "four-cs",
    }
}

fn unit_icon(idx: usize) -> PaperIconKind {
    match idx % 6 {
        0 => PaperIconKind::Shield,
        1 => PaperIconKind::Helm,
        2 => PaperIconKind::Key,
        3 => PaperIconKind::Lantern,
        4 => PaperIconKind::Compass,
        _ => PaperIconKind::Scroll,
    }
}

fn roman(idx: usize) -> &'static str {
    match idx {
        0 => "I",
        1 => "II",
        2 => "III",
        3 => "IV",
        4 => "V",
        _ => "VI",
    }
}

/// Papercraft Field Manual Index:
/// Left spread: Layered cardstock Unit sheets with cut-paper emblems, neatline rules, and subdomain study cards.
/// Right spread: Quiet Desk Ledger with italic serif stats, Timed Exam sheet, and Readiness ledger.
pub fn view(s: &AppState, t: &WorkbenchTheme, _k: &Kit) -> El {
    let mut units_col = col().w_full().max_w(780.0).gap(26.0);
    let mut next_highlighted = false;

    for (unit_idx, dom) in KCSA_DOMAINS.iter().enumerate() {
        let (unit_ink, unit_dark, unit_tint) = t.unit_colors(unit_idx);
        let guidebook_id = domain_guidebook_id(dom.name);
        let dom_name = dom.name;

        let mut sub_counts: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        for q in &s.bank {
            if q.domain == dom.name {
                let entry = sub_counts.entry(q.subdomain.as_str()).or_insert((0, 0));
                entry.1 += 1;
                if s.progress
                    .stats
                    .get(&q.id)
                    .is_some_and(|st| st.last_correct && st.correct > 0)
                {
                    entry.0 += 1;
                }
            }
        }

        let unit_total: usize = sub_counts.values().map(|(_, tot)| *tot).sum();
        let unit_mastered: usize = sub_counts.values().map(|(m, _)| *m).sum();

        // Subdomain cardstock rows inside the Unit sheet
        let mut lessons_col = col().w_full().gap(9.0);
        for (sub_idx, (sub_name, (mastered, total))) in sub_counts.into_iter().enumerate() {
            let is_complete = mastered == total && total > 0;
            let is_next = !is_complete && !next_highlighted;
            if is_next {
                next_highlighted = true;
            }
            let sub_owned = sub_name.to_string();
            let sub_click = sub_owned.clone();

            let pct = if total == 0 {
                0.0
            } else {
                (mastered as f32 / total as f32).clamp(0.0, 1.0)
            };

            let lesson_card = row()
                .key(format!("lesson-{unit_idx}-{sub_idx}"))
                .w_full()
                .px(16.0)
                .py(12.0)
                .gap(14.0)
                .center_y()
                .paper_card_nested(t)
                .fill(if is_next { unit_tint } else { t.card })
                .hover_fill(if is_next { unit_tint } else { t.card_hover })
                .paper_tile_press()
                .on_press(move |s: &mut AppState| {
                    s.start_subdomain_lesson(dom_name, &sub_click);
                })
                .child(
                    // Printed chapter mark
                    el().size(28.0, 28.0)
                        .radius(3.0)
                        .fill(if is_complete {
                            t.sage
                        } else if is_next {
                            unit_ink
                        } else {
                            t.page
                        })
                        .border(1.0, t.ink_cut.alpha(0.65))
                        .center()
                        .child(
                            text(if is_complete {
                                "✓".to_string()
                            } else {
                                format!("{}", sub_idx + 1)
                            })
                            .font(italic_num(13.0, 700.0))
                            .color(if is_complete || is_next {
                                t.core
                            } else {
                                t.ink_muted
                            }),
                        ),
                )
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(4.0)
                        .child(
                            text(sub_owned)
                                .font(serif(15.0, 700.0))
                                .color(t.ink)
                                .w_full()
                                .wrap(),
                        )
                        .child(
                            row()
                                .w_full()
                                .gap(10.0)
                                .center_y()
                                .child(
                                    el().w(96.0)
                                        .h(4.0)
                                        .radius(2.0)
                                        .fill(t.page)
                                        .border(0.75, t.ink_rule)
                                        .child(
                                            el().w_frac(pct)
                                                .h_full()
                                                .radius(2.0)
                                                .fill(unit_ink),
                                        ),
                                )
                                .child(
                                    text(format!("{mastered} / {total} cards"))
                                        .font(italic_num(12.0, 400.0))
                                        .color(t.ink_muted),
                                ),
                        ),
                )
                .child(
                    el().px(12.0)
                        .py(6.0)
                        .radius(3.0)
                        .fill(if is_next { unit_ink } else { t.page })
                        .border(1.0, t.ink_cut.alpha(0.65))
                        .child(
                            text(if is_next {
                                "BEGIN"
                            } else if is_complete {
                                "REVIEW"
                            } else {
                                "STUDY"
                            })
                            .font(small_caps(10.0))
                            .color(if is_next { t.core } else { t.ink }),
                        ),
                );

            lessons_col = lessons_col.child(lesson_card);
        }

        // Complete Layered Paper Sheet for the Unit
        let unit_sheet = col()
            .key(format!("unit-sheet-{unit_idx}"))
            .w_full()
            .padding(24.0)
            .gap(16.0)
            .paper_card(t)
            .child(
                row()
                    .w_full()
                    .gap(16.0)
                    .justify_between()
                    .items_start()
                    .child(
                        row()
                            .grow(1.0)
                            .min_w(0.0)
                            .gap(14.0)
                            .items_start()
                            .child(
                                el().padding(6.0)
                                    .radius(4.0)
                                    .fill(unit_tint)
                                    .border(1.0, t.ink_cut.alpha(0.5))
                                    .child(cut_paper_icon(unit_icon(unit_idx), unit_ink, t, 32.0)),
                            )
                            .child(
                                col()
                                    .grow(1.0)
                                    .min_w(0.0)
                                    .gap(4.0)
                                    .child(
                                        text(format!(
                                            "CHAPTER {}  ·  {}% EXAM WEIGHT  ·  {} OF {} CARDS",
                                            roman(unit_idx),
                                            dom.exam_weight_pct,
                                            unit_mastered,
                                            unit_total
                                        ))
                                        .font(small_caps(10.0))
                                        .color(unit_ink),
                                    )
                                    .child(
                                        text(dom.name)
                                            .font(serif(20.0, 700.0).tracking(-0.25))
                                            .color(t.ink)
                                            .w_full()
                                            .wrap(),
                                    )
                                    .child(
                                        text(dom.description)
                                            .font(serif(13.5, 400.0).lh(19.5))
                                            .color(t.ink_muted)
                                            .w_full()
                                            .wrap(),
                                    ),
                            ),
                    )
                    .child(
                        row()
                            .gap(8.0)
                            .child(paper_secondary_btn(
                                "ATLAS",
                                t,
                                move |s: &mut AppState| s.open_atlas_chapter(guidebook_id),
                            ))
                            .child(paper_primary_btn(
                                "DRILL",
                                unit_ink,
                                unit_dark,
                                t,
                                false,
                                move |s: &mut AppState| s.start_visual_study(Some(dom_name)),
                            )),
                    ),
            )
            .child(neatline_rule(t))
            .child(lessons_col)
            .child(
                row()
                    .w_full()
                    .px(12.0)
                    .py(8.0)
                    .radius(3.0)
                    .fill(unit_tint.alpha(0.65))
                    .child(
                        text(domain_meme_tip(dom.name))
                            .font(italic_num(12.0, 500.0).lh(17.5))
                            .color(t.ink_body)
                            .w_full()
                            .wrap(),
                    ),
            );

        units_col = units_col.child(unit_sheet);
    }

    let right_ledger = desk_ledger_rail(s, t);

    row()
        .w_full()
        .h_full()
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .h_full()
                .min_h(0.0)
                .px(36.0)
                .py(28.0)
                .items_center()
                .scroll(ScrollSpec::default())
                .child(units_col),
        )
        .child(right_ledger)
}

fn desk_ledger_rail(s: &AppState, t: &WorkbenchTheme) -> El {
    let acc = s.progress.overall_accuracy_pct();
    let domain_stats = s.progress.domain_accuracy(&s.bank);
    let (greet_title, greet_body) =
        mascot_greeting(s.progress.mastered_count(), s.progress.current_streak);

    // Adorable Kube-Cat guide welcome card (inspired by Otofu-kun manga!)
    let mascot_sheet = row()
        .w_full()
        .padding(16.0)
        .gap(14.0)
        .center_y()
        .paper_card(t)
        .child(
            el().size(76.0, 76.0)
                .radius(5.0)
                .border(1.1, t.ink_cut.alpha(0.6))
                .pixels_fit(art().get(crate::memes::ArtKey::CatGuide), SurfaceFit::Fit),
        )
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(4.0)
                .child(
                    text(greet_title)
                        .font(small_caps(9.5))
                        .color(t.terracotta)
                        .w_full()
                        .wrap(),
                )
                .child(
                    text(greet_body)
                        .font(serif(12.5, 500.0).lh(17.5))
                        .color(t.ink)
                        .w_full()
                        .wrap(),
                )
                .child(
                    el().pt(2.0).child(
                        text("Read K8s Comics & Memes →")
                            .font(italic_num(12.0, 700.0))
                            .color(t.teal)
                            .on_press(|s: &mut AppState| s.screen = Screen::Comics),
                    ),
                ),
        );

    let ledger_stats = row()
        .w_full()
        .gap(10.0)
        .child(ledger_metric(
            "STREAK",
            format!("{}", s.progress.current_streak),
            t.ochre,
            t,
        ))
        .child(ledger_metric(
            "ACCURACY",
            if s.progress.total_answered == 0 {
                "—".to_string()
            } else {
                format!("{acc:.0}%")
            },
            t.teal,
            t,
        ))
        .child(ledger_metric(
            "MASTERED",
            format!("{}", s.progress.mastered_count()),
            t.sage,
            t,
        ));

    // Timed Exam cardstock sheet
    let exam_sheet = col()
        .w_full()
        .padding(20.0)
        .gap(12.0)
        .paper_card(t)
        .child(
            row()
                .gap(10.0)
                .center_y()
                .child(cut_paper_icon(PaperIconKind::Scroll, t.terracotta, t, 26.0))
                .child(
                    col()
                        .gap(1.0)
                        .child(
                            text("EXAMINATION")
                                .font(small_caps(10.0))
                                .color(t.terracotta),
                        )
                        .child(
                            text("60-Question Mock Exam")
                                .font(serif(16.0, 700.0))
                                .color(t.ink),
                        ),
                ),
        )
        .child(
            text("Weighted to the official Linux Foundation KCSA blueprint with a 90-minute timer and flagged-item review.")
                .font(serif(13.0, 400.0).lh(19.0))
                .color(t.ink_muted)
                .w_full()
                .wrap(),
        )
        .child(
            paper_primary_btn(
                "BEGIN 60-Q EXAM",
                t.terracotta,
                t.terracotta_dark,
                t,
                false,
                |s: &mut AppState| s.start_realistic_exam(),
            )
            .w_full(),
        );

    // Domain Readiness Ledger
    let mut rows = col().w_full().gap(11.0);
    for (idx, dom) in KCSA_DOMAINS.iter().enumerate() {
        let (color, _, _) = t.unit_colors(idx);
        let (corr, att) = domain_stats.get(dom.name).copied().unwrap_or((0, 0));
        let pct = if att == 0 {
            0.0
        } else {
            (corr as f32 / att as f32) * 100.0
        };
        let fill = (pct / 100.0).clamp(0.0, 1.0);

        rows = rows.child(
            col()
                .w_full()
                .gap(5.0)
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .child(
                            text(format!("{}.  {}", roman(idx), short_name(dom.name)))
                                .font(serif(13.0, 600.0))
                                .color(t.ink),
                        )
                        .child(
                            text(if att == 0 {
                                format!("{}%", dom.exam_weight_pct)
                            } else {
                                format!("{pct:.0}%")
                            })
                            .font(italic_num(12.5, 600.0))
                            .color(if att == 0 {
                                t.ink_muted
                            } else if pct >= KCSA_PASSING_SCORE {
                                t.sage
                            } else {
                                t.terracotta
                            }),
                        ),
                )
                .child(
                    el().w_full()
                        .h(5.0)
                        .radius(2.0)
                        .fill(t.page)
                        .border(0.75, t.ink_rule)
                        .child(
                            el().w_frac(fill.max(if att > 0 { 0.04 } else { 0.0 }))
                                .h_full()
                                .radius(2.0)
                                .fill(color),
                        ),
                ),
        );
    }

    let readiness_sheet = col()
        .w_full()
        .padding(20.0)
        .gap(14.0)
        .paper_card(t)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(
                    text("READINESS LEDGER")
                        .font(small_caps(10.5))
                        .color(t.ink_muted),
                )
                .child(
                    text("75% to pass")
                        .font(italic_num(12.0, 500.0))
                        .color(t.ink_muted),
                ),
        )
        .child(neatline_rule(t))
        .child(rows)
        .child(
            paper_secondary_btn("DRILL WEAK SPOTS", t, |s: &mut AppState| {
                s.start_weak_spot_drill();
            })
            .w_full(),
        );

    let tutor_sheet = col()
        .w_full()
        .padding(18.0)
        .gap(10.0)
        .paper_card(t)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(
                    row()
                        .gap(8.0)
                        .center_y()
                        .child(cut_paper_icon(PaperIconKind::Lantern, t.teal, t, 22.0))
                        .child(text("AI TUTOR").font(small_caps(10.5)).color(t.ink)),
                )
                .child(
                    text(if s.ai_config.is_ready() {
                        "Connected"
                    } else {
                        "Not linked"
                    })
                    .font(italic_num(12.0, 500.0))
                    .color(if s.ai_config.is_ready() {
                        t.sage
                    } else {
                        t.ink_muted
                    }),
                ),
        )
        .child(
            text("Connect OpenAI, Claude, Gemini, or local Ollama to discuss any Kubernetes diagram or YAML diff.")
                .font(serif(12.5, 400.0).lh(18.0))
                .color(t.ink_muted)
                .w_full()
                .wrap(),
        )
        .child(
            paper_secondary_btn(
                if s.ai_config.is_ready() {
                    "MANAGE AI TUTOR"
                } else {
                    "CONNECT AI KEY"
                },
                t,
                |s: &mut AppState| s.screen = Screen::AiSettings,
            )
            .w_full(),
        );

    col()
        .w(364.0)
        .h_full()
        .min_h(0.0)
        .px(26.0)
        .py(28.0)
        .gap(18.0)
        .border_sides([0.0, 0.0, 0.0, 1.0], t.ink_rule)
        .scroll(ScrollSpec::default())
        .child(mascot_sheet)
        .child(ledger_stats)
        .child(exam_sheet)
        .child(readiness_sheet)
        .child(tutor_sheet)
}

fn ledger_metric(label: &str, value: String, color: rune::Color, t: &WorkbenchTheme) -> El {
    col()
        .grow(1.0)
        .min_w(0.0)
        .px(10.0)
        .py(12.0)
        .gap(3.0)
        .paper_card_nested(t)
        .items_center()
        .child(text(value).font(italic_num(21.0, 700.0)).color(color))
        .child(text(label).font(small_caps(9.0)).color(t.ink_muted))
}

fn short_name(name: &str) -> &'static str {
    match name {
        "Cloud Native Security" => "Cloud Native",
        "Kubernetes Cluster Component Security" => "Cluster Components",
        "Kubernetes Security Fundamentals" => "Fundamentals",
        "Kubernetes Threat Model" => "Threat Model",
        "Platform Security" => "Platform Security",
        "Compliance and Security Frameworks" => "Compliance",
        _ => "Domain",
    }
}
