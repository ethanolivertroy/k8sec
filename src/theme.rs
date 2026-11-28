use rune::color::srgb_decode;
use rune::{Color, Curve, Easing, El, Family, Shadow, Spring, TextStyle, Transition};
use rune_kit::{Kit, PaletteSeed};

/// Convert sRGB 0..1 components to Rune's linear-light `Color`.
pub fn srgb(r: f32, g: f32, b: f32) -> Color {
    Color {
        r: srgb_decode(r),
        g: srgb_decode(g),
        b: srgb_decode(b),
        a: 1.0,
    }
}

/// Georgia serif font stack (exact `paper-ui.md` §5 typography).
pub const SERIF: Family = Family::Named("Georgia, Times New Roman");

pub fn serif(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).family(SERIF)
}

pub fn small_caps(size: f32) -> TextStyle {
    TextStyle::new(size, 600.0)
        .family(SERIF)
        .tracking(size * 0.14)
}

pub fn italic_num(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).family(SERIF).italic()
}

/// Handcrafted Papercraft palette derived directly from `xikhar/papercraft` (`paper-ui.md` & `palettes.md`):
/// - Never pure `#fff`, never `#000`, never neon, never glossy chrome.
/// - Warm cream cardstock (`#efe0c2` / `#f4ead6`), umber ink (`#5a3a28`), kraft thickness edge (`#d9c49c`),
///   terracotta printed accent (`#a4512f`), sea-teal cool note (`#3c7370`), ochre lamp gold (`#c98f32`),
///   and printed sage (`#627340`).
/// - Night mode re-lights the desk under a warm brass lamp (`#231710` walnut surround, `#2f2017` kraft sheet).
#[derive(Clone, Copy)]
pub struct WorkbenchTheme {
    pub page: Color,           // Ground cardstock (#efe0c2)
    pub card: Color,           // Elevated paper sheet (#f4ead6)
    pub card_hover: Color,     // Slightly lifted warm sheet
    pub core: Color,           // Lit upper-left cut highlight & ink on dark prints (#fbf6ea)
    pub edge: Color,           // Cardstock thickness edge (#d9c49c)
    pub ink: Color,            // Primary warm umber ink (#5a3a28)
    pub ink_body: Color,       // 0.86 alpha body ink (5.5:1+ contrast)
    pub ink_muted: Color,      // 0.72 alpha labels & secondary ink
    pub ink_rule: Color,       // 0.42 alpha neatline rules & dividers
    pub ink_cut: Color,        // 0.78 alpha thin dark cut outline
    pub shadow_contact: Color, // Tight warm umber shadow where card touches sheet
    pub shadow_cast: Color,    // Soft wide warm umber shadow away from upper-left light
    pub shadow_nested: Color,  // Smaller cast shadow for card-on-card

    // Printed cardstock inks (matte, muted, earthy)
    pub terracotta: Color,     // Primary action & active mark (#a4512f)
    pub terracotta_dark: Color,
    pub terracotta_tint: Color,
    pub teal: Color,           // Torn header ribbon & cluster/architecture accent (#3c7370)
    pub teal_dark: Color,
    pub teal_tint: Color,
    pub ochre: Color,          // Warm lamp gold (#c98f32)
    pub ochre_dark: Color,
    pub ochre_tint: Color,
    pub sage: Color,           // Printed paper olive-sage for mastery/correct (#627340)
    pub sage_dark: Color,
    pub sage_tint: Color,
    pub rose: Color,           // Dusty terracotta-rose for threat/missed (#a84a3e)
    pub rose_dark: Color,
    pub rose_tint: Color,
    pub slate: Color,          // Printed slate-indigo for compliance/AI (#4d6073)
    pub slate_dark: Color,
    pub slate_tint: Color,
}

impl WorkbenchTheme {
    pub fn new(night: bool) -> Self {
        if !night {
            let ink = srgb(0.353, 0.227, 0.157); // #5a3a28
            let umber_shadow = srgb(0.290, 0.173, 0.133); // #4a2c22
            Self {
                page: srgb(0.937, 0.878, 0.761),       // #efe0c2
                card: srgb(0.957, 0.918, 0.839),       // #f4ead6
                card_hover: srgb(0.969, 0.937, 0.871), // #f7efde
                core: srgb(0.984, 0.965, 0.918),       // #fbf6ea
                edge: srgb(0.851, 0.769, 0.612),       // #d9c49c
                ink,
                ink_body: ink.alpha(0.88),
                ink_muted: ink.alpha(0.70),
                ink_rule: ink.alpha(0.32),
                ink_cut: umber_shadow.alpha(0.78),
                shadow_contact: umber_shadow.alpha(0.38),
                shadow_cast: umber_shadow.alpha(0.17),
                shadow_nested: umber_shadow.alpha(0.14),

                terracotta: srgb(0.643, 0.318, 0.184),      // #a4512f
                terracotta_dark: srgb(0.490, 0.231, 0.133), // #7d3b22
                terracotta_tint: srgb(0.922, 0.831, 0.725),

                teal: srgb(0.235, 0.451, 0.439),            // #3c7370
                teal_dark: srgb(0.169, 0.333, 0.325),       // #2b5553
                teal_tint: srgb(0.847, 0.886, 0.831),

                ochre: srgb(0.788, 0.561, 0.196),           // #c98f32
                ochre_dark: srgb(0.600, 0.412, 0.133),
                ochre_tint: srgb(0.945, 0.878, 0.718),

                sage: srgb(0.384, 0.451, 0.251),            // #627340
                sage_dark: srgb(0.286, 0.341, 0.180),
                sage_tint: srgb(0.875, 0.882, 0.765),

                rose: srgb(0.659, 0.290, 0.243),            // #a84a3e
                rose_dark: srgb(0.502, 0.204, 0.169),
                rose_tint: srgb(0.933, 0.824, 0.761),

                slate: srgb(0.302, 0.376, 0.451),           // #4d6073
                slate_dark: srgb(0.216, 0.275, 0.337),
                slate_tint: srgb(0.863, 0.863, 0.827),
            }
        } else {
            // Crisp Midnight Blueprint Paper (cozy Japanese night-study palette — zero muddy brown!)
            let ink = srgb(0.945, 0.914, 0.847); // #f1e9d8 warm cream ink
            let deep = srgb(0.055, 0.075, 0.110); // #0e131c deep midnight shadow
            Self {
                page: srgb(0.094, 0.118, 0.157),       // #181e28 twilight slate canvas
                card: srgb(0.133, 0.165, 0.216),       // #222a37 crisp midnight cardstock
                card_hover: srgb(0.165, 0.204, 0.263), // #2a3443 lifted sheet
                core: srgb(0.980, 0.961, 0.914),       // #faf5e9 cream highlight
                edge: srgb(0.075, 0.098, 0.133),       // crisp cardstock thickness
                ink,
                ink_body: ink.alpha(0.90),
                ink_muted: srgb(0.678, 0.722, 0.776),  // #adb8c6 calm cool-silver muted ink
                ink_rule: ink.alpha(0.18),
                ink_cut: srgb(0.243, 0.294, 0.369).alpha(0.85), // clean slate cut outline
                shadow_contact: deep.alpha(0.55),
                shadow_cast: deep.alpha(0.42),
                shadow_nested: deep.alpha(0.32),

                terracotta: srgb(0.847, 0.439, 0.318),      // #d87051 warm coral-terracotta
                terracotta_dark: srgb(0.600, 0.286, 0.200),
                terracotta_tint: srgb(0.235, 0.173, 0.176),

                teal: srgb(0.251, 0.514, 0.537),            // #408389 crisp sea-teal ribbon
                teal_dark: srgb(0.157, 0.345, 0.369),
                teal_tint: srgb(0.145, 0.227, 0.255),

                ochre: srgb(0.910, 0.710, 0.325),           // #e8b553 lantern gold
                ochre_dark: srgb(0.651, 0.486, 0.192),
                ochre_tint: srgb(0.239, 0.212, 0.149),

                sage: srgb(0.525, 0.690, 0.420),            // #86b06b botanical sage
                sage_dark: srgb(0.357, 0.486, 0.275),
                sage_tint: srgb(0.165, 0.231, 0.184),

                rose: srgb(0.855, 0.420, 0.388),            // #da6b63 dusty rose
                rose_dark: srgb(0.612, 0.271, 0.247),
                rose_tint: srgb(0.251, 0.169, 0.184),

                slate: srgb(0.541, 0.659, 0.796),           // #8aa8cb blueprint blue
                slate_dark: srgb(0.365, 0.467, 0.588),
                slate_tint: srgb(0.169, 0.212, 0.275),
            }
        }
    }

    /// Muted, printed papercraft inks for the 6 KCSA domains (never neon, never toy-box).
    pub fn unit_colors(&self, unit_index: usize) -> (Color, Color, Color) {
        match unit_index % 6 {
            0 => (self.teal, self.teal_dark, self.teal_tint),
            1 => (self.terracotta, self.terracotta_dark, self.terracotta_tint),
            2 => (self.sage, self.sage_dark, self.sage_tint),
            3 => (self.rose, self.rose_dark, self.rose_tint),
            4 => (self.ochre, self.ochre_dark, self.ochre_tint),
            _ => (self.slate, self.slate_dark, self.slate_tint),
        }
    }

    pub fn kit(&self) -> Kit {
        let mut k = Kit::from_palette(PaletteSeed {
            bg: self.card,
            fg: self.ink,
            accent: self.terracotta,
        });
        k.radius.sm = 3.0;
        k.radius.md = 5.0;
        k.radius.lg = 8.0;
        k
    }
}

/// Papercraft material surfaces + Emil Kowalski's crisp, interruptible GPU motion grammar.
pub trait PaperExt {
    fn paper_card(self, t: &WorkbenchTheme) -> Self;
    fn paper_card_nested(self, t: &WorkbenchTheme) -> Self;
    fn paper_press(self) -> Self;
    fn paper_tile_press(self) -> Self;
    fn page_transition(self) -> Self;
    fn focus_stage_transition(self) -> Self;
    fn panel_blur_transition(self) -> Self;
    fn question_slide_transition(self) -> Self;
    fn dock_slide_transition(self) -> Self;
    fn modal_card_transition(self) -> Self;
    fn smooth_spring(self) -> Self;
}

impl PaperExt for El {
    /// Layered cardstock sheet: lit upper-left cream core edge + thin dark umber cut outline
    /// + kraft thickness edge + tight contact shadow + soft warm-umber cast shadow.
    fn paper_card(self, t: &WorkbenchTheme) -> Self {
        self.radius(5.0)
            .fill(t.card)
            .border(1.25, t.ink_cut)
            .box_shadow(Shadow {
                x: 1.5,
                y: 1.5,
                blur: 0.0,
                spread: 0.0,
                color: t.core.alpha(0.68),
                inset: true,
            })
            .box_shadow(Shadow {
                x: 1.5,
                y: 2.5,
                blur: 0.0,
                spread: 0.0,
                color: t.edge,
                inset: false,
            })
            .box_shadow(Shadow {
                x: 2.0,
                y: 3.0,
                blur: 2.5,
                spread: 0.0,
                color: t.shadow_contact,
                inset: false,
            })
            .box_shadow(Shadow {
                x: 7.0,
                y: 10.0,
                blur: 16.0,
                spread: 0.0,
                color: t.shadow_cast,
                inset: false,
            })
    }

    /// Card on a card: smaller gap, tighter shadow (`paper-ui.md` §6 `.panel .panel`).
    fn paper_card_nested(self, t: &WorkbenchTheme) -> Self {
        self.radius(4.0)
            .fill(t.card)
            .border(1.1, t.ink_cut)
            .box_shadow(Shadow {
                x: 1.0,
                y: 1.0,
                blur: 0.0,
                spread: 0.0,
                color: t.core.alpha(0.55),
                inset: true,
            })
            .box_shadow(Shadow {
                x: 1.0,
                y: 2.0,
                blur: 0.0,
                spread: 0.0,
                color: t.edge,
                inset: false,
            })
            .box_shadow(Shadow {
                x: 2.0,
                y: 3.0,
                blur: 4.0,
                spread: 0.0,
                color: t.shadow_nested,
                inset: false,
            })
    }

    /// Button presses flat onto the page by its own card thickness (80ms ease-out).
    fn paper_press(self) -> Self {
        self.press_scale(0.985)
            .press_offset(1.0, 2.0)
            .press_motion(
                Curve::tween(0.08, Easing::EASE_OUT),
                Curve::tween(0.14, Easing::EASE_OUT),
            )
    }

    /// Interactive card sinks gently onto the paper ground on press.
    fn paper_tile_press(self) -> Self {
        self.press_scale(0.992)
            .press_offset(0.75, 1.5)
            .press_motion(
                Curve::tween(0.08, Easing::EASE_OUT),
                Curve::tween(0.14, Easing::EASE_OUT),
            )
    }

    /// Crisp sheet slide + fade for top-level tab/page switches.
    fn page_transition(self) -> Self {
        self.transition(Transition::opacity().combined(Transition::offset(0.0, 10.0)))
            .transition_motion(
                Curve::tween(0.22, Easing::EASE_OUT),
                Curve::tween(0.13, Easing::EASE_OUT),
            )
    }

    /// Smooth subtle scale + fade entering/leaving the open-book Study sheet.
    fn focus_stage_transition(self) -> Self {
        self.transition(Transition::scale(0.985))
            .transition_motion(
                Curve::tween(0.22, Easing::EASE_OUT),
                Curve::tween(0.14, Easing::EASE_OUT),
            )
    }

    /// Seamless blur-masked crossfade between Diagram, YAML Diff, AI Tutor, and Atlas Guidebooks.
    fn panel_blur_transition(self) -> Self {
        self.transition(Transition::blur_replace())
            .transition_motion(
                Curve::tween(0.20, Easing::EASE_OUT),
                Curve::tween(0.12, Easing::EASE_OUT),
            )
    }

    /// Subtle page-turn horizontal glide between questions.
    fn question_slide_transition(self) -> Self {
        let enter = Transition::opacity().combined(Transition::offset(16.0, 0.0));
        let exit = Transition::opacity().combined(Transition::offset(-10.0, 0.0));
        self.transition(Transition::asymmetric(enter, exit))
            .transition_motion(
                Curve::tween(0.22, Easing::EASE_OUT),
                Curve::tween(0.13, Easing::EASE_OUT),
            )
    }

    /// Bottom feedback sheet slides smoothly up from the lower edge.
    fn dock_slide_transition(self) -> Self {
        self.transition(Transition::opacity().combined(Transition::offset(0.0, 16.0)))
            .transition_motion(
                Curve::tween(0.22, Easing::EASE_OUT),
                Curve::tween(0.14, Easing::EASE_OUT),
            )
    }

    /// Centered sheet modal scales cleanly from 0.95 (never 0).
    fn modal_card_transition(self) -> Self {
        self.transition(Transition::scale(0.95))
            .transition_motion(
                Curve::tween(0.22, Easing::EASE_OUT),
                Curve::tween(0.14, Easing::EASE_OUT),
            )
    }

    /// Critically damped spring for ink progress rules and active tabs.
    fn smooth_spring(self) -> Self {
        self.motion(Spring::new(0.28, 0.0))
    }
}
