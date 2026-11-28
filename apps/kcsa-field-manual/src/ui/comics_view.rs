use crate::art::art;
use crate::memes::COMIC_STRIPS;
use crate::paper::neatline_rule;
use crate::state::AppState;
use crate::theme::{PaperExt, WorkbenchTheme, italic_num, serif, small_caps};
use crate::ui::{LayoutCtx, paper_primary_btn, paper_stamp};
use rune::{El, ScrollSpec, SurfaceFit, col, el, row, text};
use rune_kit::Kit;

/// Fun, visual K8s Security Manga & Meme Gallery:
/// Papercraft-manga strips that make KCSA concepts impossible to forget!
pub fn view(_s: &AppState, t: &WorkbenchTheme, _k: &Kit, ly: LayoutCtx) -> El {
    let catalog = art();
    let compact = ly.is_compact();
    let img_max_w = (ly.width - ly.page_px() * 2.0 - ly.card_pad() * 2.0 - 8.0).clamp(240.0, 740.0);

    let header = col()
        .w_full()
        .gap(5.0)
        .child(
            text("ILLUSTRATED K8S HUMOR & STUDY BREAK")
                .font(small_caps(10.5))
                .color(t.terracotta),
        )
        .child(
            text("Kube-Cat's Security Comics & Memes")
                .font(serif(if compact { 22.0 } else { 28.0 }, 700.0).tracking(-0.4))
                .color(t.ink)
                .w_full()
                .wrap(),
        )
        .child(
            text("Because nothing cements 401 vs. 403 or `privileged: true` panic faster than a good comic strip.")
                .font(serif(if compact { 13.5 } else { 14.5 }, 400.0).lh(20.5))
                .color(t.ink_muted)
                .w_full()
                .wrap(),
        );

    let mut cards = col().w_full().gap(if compact { 18.0 } else { 24.0 });

    for (idx, strip) in COMIC_STRIPS.iter().enumerate() {
        let (accent, accent_dark, tint) = t.unit_colors(idx);
        let domain = strip.domain;
        let is_wide = strip.art_key.is_wide_comic();
        let zoom_title = strip.title.to_string();
        let zoom_punch = strip.punchline.to_string();
        let zoom_key = strip.art_key;

        let img_el = if is_wide {
            let w = img_max_w;
            let h = w * (9.0 / 16.0);
            el().w(w)
                .h(h)
                .radius(4.0)
                .paper_tile_press()
                .on_press(move |s: &mut AppState| {
                    s.zoomed_comic = Some((zoom_title.clone(), zoom_punch.clone(), zoom_key));
                })
                .pixels_fit(catalog.get(strip.art_key), SurfaceFit::Fit)
        } else {
            let side = img_max_w.min(320.0);
            el().w(side)
                .h(side)
                .radius(4.0)
                .border(1.1, t.ink_cut.alpha(0.55))
                .paper_tile_press()
                .on_press(move |s: &mut AppState| {
                    s.zoomed_comic = Some((zoom_title.clone(), zoom_punch.clone(), zoom_key));
                })
                .pixels_fit(catalog.get(strip.art_key), SurfaceFit::Fit)
        };

        let title_col = col()
            .grow(1.0)
            .min_w(0.0)
            .gap(5.0)
            .child(paper_stamp(strip.domain, accent, tint, t))
            .child(
                text(strip.title)
                    .font(serif(if compact { 18.0 } else { 21.0 }, 700.0).tracking(-0.25))
                    .color(t.ink)
                    .w_full()
                    .wrap(),
            )
            .child(
                text(strip.caption)
                    .font(serif(13.5, 400.0).lh(19.5))
                    .color(t.ink_muted)
                    .w_full()
                    .wrap(),
            );

        let drill_btn = paper_primary_btn(
            "DRILL THIS TOPIC",
            accent,
            accent_dark,
            t,
            false,
            move |s: &mut AppState| s.start_visual_study(Some(domain)),
        );

        let card_header = if compact {
            col().w_full().gap(12.0).child(title_col).child(drill_btn)
        } else {
            row()
                .w_full()
                .justify_between()
                .items_start()
                .gap(16.0)
                .child(title_col)
                .child(drill_btn)
        };

        let card = col()
            .key(format!("comic-{}", strip.id))
            .w_full()
            .padding(ly.card_pad())
            .gap(14.0)
            .paper_card(t)
            .child(card_header)
            .child(neatline_rule(t))
            .child(col().w_full().items_center().child(img_el))
            .child(
                row()
                    .w_full()
                    .px(14.0)
                    .py(10.0)
                    .radius(4.0)
                    .fill(tint)
                    .border(1.0, t.ink_rule)
                    .child(
                        text(strip.punchline)
                            .font(italic_num(13.0, 600.0).lh(19.0))
                            .color(t.ink)
                            .w_full()
                            .wrap(),
                    ),
            );

        cards = cards.child(card);
    }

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
                .max_w(880.0)
                .gap(20.0)
                .child(header)
                .child(cards),
        )
}
