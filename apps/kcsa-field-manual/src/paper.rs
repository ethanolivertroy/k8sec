use crate::theme::WorkbenchTheme;
use rune::{Color, El, LineCap, Shape, canvas, canvas_with};

/// Hand-torn sea-teal paper ribbon across the top of the page (directly inspired by `paper-ui.jpg`).
/// Uses deterministic pseudo-noise so the torn cotton-fibre edge stays crisp and stable on resize.
pub fn torn_header_ribbon(t: &WorkbenchTheme, height: f32) -> El {
    let teal = t.teal;
    let core = t.core.alpha(0.85);
    let shadow = t.shadow_contact.alpha(0.32);
    let ink = t.ink_cut.alpha(0.55);

    canvas_with(move |[w, h], _| {
        let steps = ((w / 10.0).ceil() as usize).max(24);
        let tear_y = (h - 7.0).max(8.0);

        let mut tear_pts: Vec<[f32; 2]> = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let x = (i as f32 / steps as f32) * w;
            // Multi-frequency deterministic tear edge
            let n = ((i as f32 * 1.73).sin() * 2.4)
                + ((i as f32 * 4.31).cos() * 1.35)
                + ((i as f32 * 9.17).sin() * 0.7);
            let y = (tear_y + n).clamp(h - 13.0, h - 2.0);
            tear_pts.push([x, y]);
        }

        // Shadow polygon slightly below tear
        let mut shadow_poly = Vec::with_capacity(steps + 3);
        shadow_poly.push([0.0, 0.0]);
        shadow_poly.push([w, 0.0]);
        for &[x, y] in tear_pts.iter().rev() {
            shadow_poly.push([x, y + 3.0]);
        }

        // Pale torn cotton-paper fibre strip peeking 1.6pt under the sea-teal ink
        let mut fibre_poly = Vec::with_capacity(steps + 3);
        fibre_poly.push([0.0, 0.0]);
        fibre_poly.push([w, 0.0]);
        for &[x, y] in tear_pts.iter().rev() {
            fibre_poly.push([x, y + 1.5]);
        }

        // Main sea-teal cardstock ribbon
        let mut teal_poly = Vec::with_capacity(steps + 3);
        teal_poly.push([0.0, 0.0]);
        teal_poly.push([w, 0.0]);
        for &[x, y] in tear_pts.iter().rev() {
            teal_poly.push([x, y]);
        }

        Shape::new()
            .fill(shadow_poly, shadow)
            .fill(fibre_poly, core)
            .fill(teal_poly, teal)
            .stroke_with(tear_pts, false, 0.9, LineCap::Round, ink)
    })
    .w_full()
    .h(height)
}

/// Hand-drawn double neatline horizontal divider (`paper-ui.md` §3).
pub fn neatline_rule(t: &WorkbenchTheme) -> El {
    let ink = t.ink_rule;
    let light = t.core.alpha(0.5);
    canvas_with(move |[w, h], _| {
        let y = h * 0.5;
        Shape::new()
            .line([0.0, y], [w, y], 1.0, LineCap::Butt, ink)
            .line([0.0, y + 1.5], [w, y + 1.5], 0.8, LineCap::Butt, light)
    })
    .w_full()
    .h(4.0)
}

#[derive(Clone, Copy)]
pub enum PaperIconKind {
    Helm,     // Kubernetes cluster / Learn
    Shield,   // Security Fundamentals / Cloud Native
    Key,      // RBAC / AuthN / Secrets
    Compass,  // Architecture Atlas
    Lantern,  // AI Tutor
    Scroll,   // Compliance / Exam
}

/// Cut-paper 2-layer cardstock icon (`paper-ui.md` §4):
/// Warm cast shadow + coloured cardstock shape + lit upper-left cream core edge + thin dark umber outline.
pub fn cut_paper_icon(kind: PaperIconKind, fill: Color, t: &WorkbenchTheme, size: f32) -> El {
    let dark = t.ink_cut;
    let core = t.core.alpha(0.75);
    let shadow = t.shadow_contact.alpha(0.32);
    let ochre = t.ochre;

    let shape = match kind {
        PaperIconKind::Helm => {
            // Cut-paper Kubernetes 7-spoke helm emblem
            let outer = "M 16 3 L 26 8 L 29 19 L 22 28 L 10 28 L 3 19 L 6 8 Z";
            let inner = "M 16 10 L 21 13 L 22 18 L 19 22 L 13 22 L 10 18 L 11 13 Z";
            Shape::new()
                .view_box(32.0, 32.0)
                .fill_svg(outer, fill)
                .stroke_svg(outer, 1.5, LineCap::Round, dark)
                .fill_svg(inner, t.card)
                .stroke_svg(inner, 1.2, LineCap::Round, dark)
                .line([16.0, 3.0], [16.0, 10.0], 1.4, LineCap::Round, dark)
                .line([26.0, 8.0], [21.0, 13.0], 1.4, LineCap::Round, dark)
                .line([6.0, 8.0], [11.0, 13.0], 1.4, LineCap::Round, dark)
                .line([29.0, 19.0], [22.0, 18.0], 1.4, LineCap::Round, dark)
                .line([3.0, 19.0], [10.0, 18.0], 1.4, LineCap::Round, dark)
        }
        PaperIconKind::Shield => {
            let body = "M 16 3 L 27 7 L 26 17 C 25 23 21 27 16 29 C 11 27 7 23 6 17 L 5 7 Z";
            let inner = "M 16 7 L 23 9.5 L 22.3 16.5 C 21.6 20.8 19 23.8 16 25.2";
            Shape::new()
                .view_box(32.0, 32.0)
                .fill_svg(body, fill)
                .stroke_svg(inner, 1.2, LineCap::Round, core)
                .stroke_svg(body, 1.5, LineCap::Round, dark)
                .line([16.0, 7.0], [16.0, 25.0], 1.1, LineCap::Round, dark.alpha(0.55))
        }
        PaperIconKind::Key => {
            // Directly echoing the cut-paper key in `paper-ui.jpg`!
            let ring = "M 10 10 C 13.5 10 16 12.5 16 16 C 16 19.5 13.5 22 10 22 C 6.5 22 4 19.5 4 16 C 4 12.5 6.5 10 10 10 Z";
            let shaft = "M 15 14 L 28 14 L 28 18 L 25 18 L 25 22 L 22 22 L 22 18 L 19 18 L 19 21 L 16.5 21 L 16.5 18 L 15 18 Z";
            let hole = "M 10 13.5 C 11.4 13.5 12.5 14.6 12.5 16 C 12.5 17.4 11.4 18.5 10 18.5 C 8.6 18.5 7.5 17.4 7.5 16 C 7.5 14.6 8.6 13.5 10 13.5 Z";
            Shape::new()
                .view_box(32.0, 32.0)
                .fill_svg(shaft, fill)
                .fill_svg(ring, fill)
                .stroke_svg(shaft, 1.4, LineCap::Round, dark)
                .stroke_svg(ring, 1.4, LineCap::Round, dark)
                .fill_svg(hole, t.card)
                .stroke_svg(hole, 1.2, LineCap::Round, dark)
        }
        PaperIconKind::Compass => {
            let disc = "M 16 3 C 23.2 3 29 8.8 29 16 C 29 23.2 23.2 29 16 29 C 8.8 29 3 23.2 3 16 C 3 8.8 8.8 3 16 3 Z";
            let needle_n = "M 16 7 L 20 16 L 16 14 L 12 16 Z";
            let needle_s = "M 16 25 L 12 16 L 16 18 L 20 16 Z";
            Shape::new()
                .view_box(32.0, 32.0)
                .fill_svg(disc, t.card)
                .stroke_svg(disc, 1.5, LineCap::Round, dark)
                .fill_svg(needle_n, fill)
                .fill_svg(needle_s, ochre)
                .stroke_svg(needle_n, 1.2, LineCap::Round, dark)
                .stroke_svg(needle_s, 1.2, LineCap::Round, dark)
        }
        PaperIconKind::Lantern => {
            // Directly echoing the cut-paper lantern in `paper-ui.jpg`!
            let cap = "M 11 9 L 16 4 L 21 9 L 25 11 L 7 11 Z";
            let glass = "M 9 11 L 23 11 L 21 24 L 11 24 Z";
            let base = "M 8 24 L 24 24 L 25 28 L 7 28 Z";
            Shape::new()
                .view_box(32.0, 32.0)
                .fill_svg(glass, ochre)
                .fill_svg(cap, fill)
                .fill_svg(base, fill)
                .stroke_svg(glass, 1.4, LineCap::Round, dark)
                .stroke_svg(cap, 1.4, LineCap::Round, dark)
                .stroke_svg(base, 1.4, LineCap::Round, dark)
                .line([16.0, 11.0], [16.0, 24.0], 1.1, LineCap::Round, dark.alpha(0.6))
        }
        PaperIconKind::Scroll => {
            let sheet = "M 7 5 L 25 5 L 25 27 L 7 27 Z";
            Shape::new()
                .view_box(32.0, 32.0)
                .fill_svg(sheet, fill)
                .stroke_svg(sheet, 1.5, LineCap::Round, dark)
                .line([11.0, 11.0], [21.0, 11.0], 1.4, LineCap::Round, core)
                .line([11.0, 16.0], [21.0, 16.0], 1.4, LineCap::Round, core)
                .line([11.0, 21.0], [18.0, 21.0], 1.4, LineCap::Round, core)
        }
    };

    let _ = shadow;
    canvas(shape).size(size, size)
}
