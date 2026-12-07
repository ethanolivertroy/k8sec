use crate::art::art;
use crate::atlas::{ATLAS_CHAPTERS, find_chapter};
use crate::memes::{comic_for_atlas, diagram_for_atlas};
use crate::paper::{PaperIconKind, cut_paper_icon, neatline_rule};
use crate::state::AppState;
use crate::theme::{PaperExt, WorkbenchTheme, italic_num, serif, small_caps};
use crate::ui::{LayoutCtx, paper_primary_btn, paper_secondary_btn, paper_stamp};
use rune::{El, ScrollSpec, SurfaceFit, col, el, row, text};
use rune_kit::{Kit, Markdown};

/// Papercraft Study Guides — open field guide with chapter index sheets, Kube-Kat comics, and Eraser diagrams.
pub fn view(s: &AppState, t: &WorkbenchTheme, k: &Kit, ly: LayoutCtx) -> El {
    let chapter = find_chapter(&s.atlas_chapter_id);
    let side_rail = ly.width >= 1020.0;
    let compact = ly.is_compact();

    let diag_key = diagram_for_atlas(chapter.id);
    let diag_title = chapter.title.to_string();
    let diag_sub = chapter.subtitle.to_string();
    let diag_title_btn = diag_title.clone();
    let diag_sub_btn = diag_sub.clone();
    let drill_domain = chapter.domain;

    let comic = comic_for_atlas(chapter.id);
    let comic_title = comic.title.to_string();
    let comic_punchline = comic.punchline.to_string();
    let comic_key = comic.art_key;

    let avail_w = if side_rail {
        (ly.width - 292.0 - 64.0 - 56.0).clamp(320.0, 680.0)
    } else {
        (ly.width - ly.page_px() * 2.0 - ly.card_pad() * 2.0 - 8.0).clamp(240.0, 680.0)
    };
    let comic_h = avail_w * (9.0 / 16.0);
    let diag_h = avail_w * 0.54;

    let title_block = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(6.0)
        .child(
            row()
                .gap(8.0)
                .flex_wrap()
                .child(paper_stamp(chapter.domain, t.teal, t.teal_tint, t))
                .child(paper_stamp(chapter.exam_weight, t.ochre_dark, t.ochre_tint, t)),
        )
        .child(
            text(chapter.title)
                .font(serif(if compact { 20.0 } else { 25.0 }, 700.0).tracking(-0.3))
                .color(t.ink)
                .w_full()
                .wrap(),
        )
        .child(
            text(chapter.subtitle)
                .font(serif(if compact { 13.5 } else { 14.5 }, 400.0).lh(20.0))
                .color(t.ink_muted)
                .w_full()
                .wrap(),
        );

    let action_btns = row()
        .gap(8.0)
        .child(paper_secondary_btn("ZOOM", t, move |s: &mut AppState| {
            s.zoomed_comic = Some((diag_title_btn.clone(), diag_sub_btn.clone(), diag_key));
        }))
        .child(paper_primary_btn(
            "DRILL DOMAIN",
            t.terracotta,
            t.terracotta_dark,
            t,
            false,
            move |s: &mut AppState| {
                s.start_visual_study(Some(drill_domain));
            },
        ));

    let sheet_header = if compact {
        col().w_full().gap(12.0).child(title_block).child(action_btns)
    } else {
        row()
            .w_full()
            .justify_between()
            .items_start()
            .gap(16.0)
            .child(title_block)
            .child(action_btns)
    };

    let main_sheet = col()
        .key(format!("atlas-chapter-{}", chapter.id))
        .w_full()
        .max_w(860.0)
        .padding(ly.card_pad())
        .gap(18.0)
        .paper_card(t)
        .panel_blur_transition()
        .child(sheet_header)
        .child(neatline_rule(t))
        .child(
            col()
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
                            text(if compact { "Tap to zoom" } else { "Click to zoom" })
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
                            el().w(avail_w)
                                .h(comic_h)
                                .radius(5.0)
                                .pixels_fit(art().get(comic_key), SurfaceFit::Fit),
                        ),
                ),
        )
        .child(neatline_rule(t))
        .child(
            col()
                .w_full()
                .gap(8.0)
                .child(
                    row()
                        .w_full()
                        .gap(8.0)
                        .justify_between()
                        .center_y()
                        .child(
                            text("ARCHITECTURE DIAGRAM")
                                .font(small_caps(9.5))
                                .color(t.teal)
                                .grow(1.0)
                                .min_w(0.0),
                        )
                        .child(
                            text(if compact { "Tap to zoom" } else { "Click to zoom" })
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
                            s.zoomed_comic =
                                Some((diag_title.clone(), diag_sub.clone(), diag_key));
                        })
                        .child(
                            el().w(avail_w)
                                .h(diag_h)
                                .radius(5.0)
                                .pixels_fit(art().get(diag_key), SurfaceFit::Fit),
                        ),
                ),
        )
        .child(neatline_rule(t))
        .child(
            Markdown::new(chapter.deep_dive_markdown)
                .build(k)
                .key(format!("atlas-md-{}", chapter.id)),
        );

    if side_rail {
        let mut chapter_list = col()
            .w(292.0)
            .h_full()
            .min_h(0.0)
            .padding(20.0)
            .gap(9.0)
            .border_sides([0.0, 1.0, 0.0, 0.0], t.ink_rule)
            .scroll(ScrollSpec::default())
            .child(
                row()
                    .gap(8.0)
                    .center_y()
                    .pb(4.0)
                    .child(cut_paper_icon(PaperIconKind::Compass, t.teal, t, 20.0))
                    .child(
                        text("STUDY GUIDES")
                            .font(small_caps(10.5))
                            .color(t.ink_muted),
                    ),
            );

        for (idx, ch) in ATLAS_CHAPTERS.iter().enumerate() {
            let active = ch.id == chapter.id;
            let (color, _, tint) = t.unit_colors(idx);
            let id = ch.id;
            chapter_list = chapter_list.child(
                col()
                    .key(format!("atlas-{id}"))
                    .w_full()
                    .px(14.0)
                    .py(11.0)
                    .gap(3.0)
                    .paper_card_nested(t)
                    .fill(if active { tint } else { t.card })
                    .hover_fill(if active { tint } else { t.card_hover })
                    .smooth_spring()
                    .paper_tile_press()
                    .on_press(move |s: &mut AppState| s.atlas_chapter_id = id.to_string())
                    .child(
                        text(ch.title)
                            .font(serif(13.5, if active { 700.0 } else { 600.0 }).lh(18.5))
                            .color(t.ink)
                            .w_full()
                            .wrap(),
                    )
                    .child(
                        text(ch.exam_weight)
                            .font(italic_num(11.5, 500.0))
                            .color(if active { color } else { t.ink_muted }),
                    ),
            );
        }

        let main_pane = col()
            .grow(1.0)
            .min_w(0.0)
            .h_full()
            .min_h(0.0)
            .px(32.0)
            .py(28.0)
            .items_center()
            .scroll(ScrollSpec::default())
            .child(main_sheet);

        row().w_full().h_full().child(chapter_list).child(main_pane)
    } else {
        // Responsive chapter picker chips above the Atlas sheet on narrow/split screens!
        let mut chips = row().w_full().gap(8.0).flex_wrap();
        for (idx, ch) in ATLAS_CHAPTERS.iter().enumerate() {
            let active = ch.id == chapter.id;
            let (_, _, tint) = t.unit_colors(idx);
            let id = ch.id;
            chips = chips.child(
                el().key(format!("atlas-chip-{id}"))
                    .px(11.0)
                    .py(7.0)
                    .radius(4.0)
                    .paper_card_nested(t)
                    .fill(if active { tint } else { t.card })
                    .hover_fill(if active { tint } else { t.card_hover })
                    .paper_press()
                    .on_press(move |s: &mut AppState| s.atlas_chapter_id = id.to_string())
                    .child(
                        text(ch.title)
                            .font(serif(12.0, if active { 700.0 } else { 500.0 }))
                            .color(t.ink),
                    ),
            );
        }

        let picker_card = col()
            .w_full()
            .max_w(860.0)
            .padding(ly.card_pad())
            .gap(10.0)
            .paper_card(t)
            .child(
                row()
                    .gap(8.0)
                    .center_y()
                    .child(cut_paper_icon(PaperIconKind::Compass, t.teal, t, 18.0))
                    .child(
                        text("STUDY GUIDES")
                            .font(small_caps(10.0))
                            .color(t.ink_muted),
                    ),
            )
            .child(chips);

        col()
            .w_full()
            .h_full()
            .min_h(0.0)
            .pl(ly.page_px() + ly.safe_left())
            .pr(ly.page_px() + ly.safe_right())
            .pt(20.0)
            .pb(24.0 + ly.safe_bottom())
            .gap(16.0)
            .items_center()
            .scroll(ScrollSpec::default())
            .child(picker_card)
            .child(main_sheet)
    }
}
