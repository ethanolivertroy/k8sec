use crate::art::art;
use crate::atlas::{ATLAS_CHAPTERS, find_chapter};
use crate::memes::comic_for_atlas;
use crate::paper::{PaperIconKind, cut_paper_icon, neatline_rule};
use crate::state::AppState;
use crate::theme::{PaperExt, WorkbenchTheme, italic_num, serif, small_caps};
use crate::ui::{paper_primary_btn, paper_secondary_btn, paper_stamp};
use rune::{El, ScrollSpec, SurfaceFit, col, el, row, text};
use rune_kit::markdown::MarkdownStyle;
use rune_kit::{Kit, Markdown};

/// Papercraft Architecture Atlas — open field guide with chapter index sheets and full Mermaid diagrams.
pub fn view(s: &AppState, t: &WorkbenchTheme, k: &Kit) -> El {
    let chapter = find_chapter(&s.atlas_chapter_id);
    let md_style = MarkdownStyle::from_kit(k);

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
                    text("ATLAS CHAPTERS")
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

    let diagram_el =
        rune_kit::mermaid::render(chapter.diagram_mermaid, &md_style).unwrap_or_else(|| {
            text(chapter.diagram_mermaid)
                .font(serif(12.5, 400.0))
                .color(t.ink_muted)
        });

    let zoom_title = chapter.title.to_string();
    let zoom_src = chapter.diagram_mermaid.to_string();
    let drill_domain = chapter.domain;

    let comic = comic_for_atlas(chapter.id);
    let comic_title = comic.title.to_string();
    let comic_punchline = comic.punchline.to_string();
    let comic_key = comic.art_key;

    let main_sheet = col()
        .key(format!("atlas-chapter-{}", chapter.id))
        .w_full()
        .max_w(860.0)
        .padding(28.0)
        .gap(20.0)
        .paper_card(t)
        .panel_blur_transition()
        .child(
            row()
                .w_full()
                .justify_between()
                .items_start()
                .gap(16.0)
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(6.0)
                        .child(
                            row()
                                .gap(8.0)
                                .child(paper_stamp(chapter.domain, t.teal, t.teal_tint, t))
                                .child(paper_stamp(chapter.exam_weight, t.ochre_dark, t.ochre_tint, t)),
                        )
                        .child(
                            text(chapter.title)
                                .font(serif(25.0, 700.0).tracking(-0.3))
                                .color(t.ink)
                                .w_full()
                                .wrap(),
                        )
                        .child(
                            text(chapter.subtitle)
                                .font(serif(14.5, 400.0).lh(20.5))
                                .color(t.ink_muted)
                                .w_full()
                                .wrap(),
                        ),
                )
                .child(
                    row()
                        .gap(8.0)
                        .child(paper_secondary_btn("ZOOM", t, move |s: &mut AppState| {
                            s.zoomed_mermaid = Some((zoom_title.clone(), zoom_src.clone()));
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
                        )),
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
                        .justify_between()
                        .center_y()
                        .child(
                            text(format!("KUBE-CAT COMIC · {}", comic.title.to_uppercase()))
                                .font(small_caps(10.0))
                                .color(t.terracotta),
                        )
                        .child(
                            text("Click to zoom")
                                .font(italic_num(11.5, 500.0))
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
                            el().w(680.0)
                                .h(382.0)
                                .radius(5.0)
                                .pixels_fit(art().get(comic_key), SurfaceFit::Fit),
                        ),
                ),
        )
        .child(neatline_rule(t))
        .child(col().w_full().items_center().child(diagram_el))
        .child(neatline_rule(t))
        .child(
            Markdown::new(chapter.deep_dive_markdown)
                .build(k)
                .key(format!("atlas-md-{}", chapter.id)),
        );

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
}
