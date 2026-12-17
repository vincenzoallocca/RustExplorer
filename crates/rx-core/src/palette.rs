//! The window's sets of colours (Jasny, Ciemny, and the navy enamel of its bars in both) as plain
//! RGB, and the WCAG contrast rule they are tested against; the window turns them into egui colours.

/// One set of the window's colours. Generic so the window can hold the same set as egui colours.
#[derive(Clone, Copy, Debug)]
pub struct Palette<C> {
    /// the foot of dialogs (in SHELL: the navy of the title, route and status bars and the tree)
    pub bar: C,
    /// the file list
    pub content: C,
    /// tree, preview, tabs strip, address bar
    pub pane: C,
    /// hairlines between parts of the window
    pub line: C,
    pub text: C,
    /// labels, hints, inactive tabs
    pub dim: C,
    pub accent: C,
    /// the primary (accent) button hovered and pressed, and text on any accent fill
    pub accent_hover: C,
    pub accent_press: C,
    pub on_accent: C,
    /// a selected row, and a selected row of the inactive pane or the tree's current folder
    pub sel: C,
    pub nav_sel: C,
    /// a tree row under the pointer
    pub row_hover: C,
    /// warnings and errors
    pub red: C,
    /// VirusTotal: suspicious
    pub warn: C,
    /// hidden files once shown
    pub faded: C,
    /// files created or changed in the last 3 hours
    pub new_text: C,
    /// text fields, buttons of dialogs, cards, menus and dialogs
    pub field: C,
    /// egui's own widget fill (check boxes, radio buttons)
    pub widget: C,
    /// the empty part of a fill bar (disk use)
    pub track: C,
    /// the transit lines under the tab strips: the left (or only) pane's, and the right pane's
    pub line_a: C,
    pub line_b: C,
}

impl<C: Copy> Palette<C> {
    pub fn map<D>(&self, f: impl Fn(C) -> D) -> Palette<D> {
        Palette {
            bar: f(self.bar),
            content: f(self.content),
            pane: f(self.pane),
            line: f(self.line),
            text: f(self.text),
            dim: f(self.dim),
            accent: f(self.accent),
            accent_hover: f(self.accent_hover),
            accent_press: f(self.accent_press),
            on_accent: f(self.on_accent),
            sel: f(self.sel),
            nav_sel: f(self.nav_sel),
            row_hover: f(self.row_hover),
            red: f(self.red),
            warn: f(self.warn),
            faded: f(self.faded),
            new_text: f(self.new_text),
            field: f(self.field),
            widget: f(self.widget),
            track: f(self.track),
            line_a: f(self.line_a),
            line_b: f(self.line_b),
        }
    }
}

/// The light look: porcelain ground, navy ink, cobalt accent.
pub const LIGHT: Palette<[u8; 3]> = Palette {
    bar: [0xED, 0xEB, 0xE5],
    content: [0xF6, 0xF5, 0xF1],
    pane: [0xED, 0xEB, 0xE5],
    line: [0xDA, 0xD6, 0xCC],
    text: [0x1B, 0x22, 0x33],
    dim: [0x55, 0x5B, 0x69],
    accent: [0x1E, 0x5B, 0xC6],
    accent_hover: [0x1A, 0x4F, 0xAD],
    accent_press: [0x16, 0x44, 0x96],
    on_accent: [0xFF, 0xFF, 0xFF],
    sel: [0xDC, 0xE6, 0xF8],
    nav_sel: [0xE4, 0xE1, 0xD8],
    row_hover: [0xEA, 0xE7, 0xDF],
    red: [0xB3, 0x26, 0x1E],
    warn: [0xB2, 0x54, 0x00],
    faded: [0x8A, 0x8A, 0x8A],
    new_text: [0x18, 0x6B, 0x37],
    field: [0xFF, 0xFF, 0xFF],
    widget: [0xEF, 0xED, 0xE7],
    track: [0xDA, 0xD6, 0xCC],
    line_a: [0x1E, 0x5B, 0xC6],
    line_b: [0xD7, 0x26, 0x2E],
};

/// The dark look: navy-black ground, lighter surfaces sit higher, inks lightened for it.
pub const DARK: Palette<[u8; 3]> = Palette {
    bar: [0x13, 0x20, 0x3B],
    content: [0x0F, 0x16, 0x26],
    // a step lighter than the bars' navy, so the panes' edge shows against it
    pane: [0x21, 0x2E, 0x4C],
    line: [0x2A, 0x37, 0x56],
    text: [0xEE, 0xF1, 0xF7],
    dim: [0xB8, 0xC2, 0xD6],
    accent: [0x8D, 0xB2, 0xF7],
    accent_hover: [0x7D, 0xA4, 0xEE],
    accent_press: [0x6D, 0x96, 0xE4],
    on_accent: [0x0B, 0x12, 0x22],
    sel: [0x1F, 0x37, 0x66],
    nav_sel: [0x24, 0x31, 0x4D],
    row_hover: [0x1B, 0x26, 0x3F],
    red: [0xFF, 0x9A, 0xA0],
    warn: [0xFF, 0xB4, 0x5C],
    faded: [0xB4, 0xBC, 0xCC],
    new_text: [0x74, 0xD3, 0x88],
    field: [0x1C, 0x28, 0x40],
    widget: [0x26, 0x32, 0x4D],
    track: [0x2E, 0x3B, 0x5C],
    line_a: [0x4C, 0x86, 0xE8],
    line_b: [0xE8, 0x47, 0x4E],
};

/// The navy enamel of the title, route and status bars and the folder tree, in both looks.
pub const SHELL: Palette<[u8; 3]> = Palette {
    bar: [0x13, 0x20, 0x3B],
    content: [0x13, 0x20, 0x3B],
    pane: [0x13, 0x20, 0x3B],
    line: [0x2E, 0x3B, 0x5C],
    text: [0xF2, 0xF4, 0xF8],
    dim: [0xC9, 0xD2, 0xE6],
    accent: [0x8D, 0xB2, 0xF7],
    accent_hover: [0x7D, 0xA4, 0xEE],
    accent_press: [0x6D, 0x96, 0xE4],
    on_accent: [0x0B, 0x12, 0x22],
    sel: [0x24, 0x41, 0x7A],
    nav_sel: [0x22, 0x30, 0x4F],
    row_hover: [0x1C, 0x2A, 0x47],
    red: [0xFF, 0x8A, 0x8F],
    warn: [0xFF, 0xB4, 0x5C],
    faded: [0xB4, 0xBC, 0xCC],
    new_text: [0x7E, 0xD4, 0x92],
    field: [0x22, 0x30, 0x4F],
    widget: [0x2A, 0x37, 0x56],
    track: [0x2E, 0x3B, 0x5C],
    line_a: [0x4C, 0x86, 0xE8],
    line_b: [0xE8, 0x47, 0x4E],
};

/// WCAG 2 contrast ratio of two opaque colours (1 to 21).
pub fn contrast(a: [u8; 3], b: [u8; 3]) -> f32 {
    let lum = |c: [u8; 3]| {
        let ch = |v: u8| {
            let v = v as f32 / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * ch(c[0]) + 0.7152 * ch(c[1]) + 0.0722 * ch(c[2])
    };
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wcag_formula() {
        assert!((contrast([0, 0, 0], [255, 255, 255]) - 21.0).abs() < 0.01);
        assert!((contrast([0x77, 0x77, 0x77], [255, 255, 255]) - 4.48).abs() < 0.01);
    }

    /// `top` at opacity `a` over `bg`, as egui blends (on sRGB values).
    fn over(bg: [u8; 3], top: [u8; 3], a: f32) -> [u8; 3] {
        std::array::from_fn(|i| (bg[i] as f32 * (1.0 - a) + top[i] as f32 * a).round() as u8)
    }

    #[test]
    fn blend_as_egui() {
        // the share bar on a selected dark row, as measured on a screenshot
        // (the dark look's former sel and accent, the colours of that screenshot)
        assert_eq!(over([0x12, 0x40, 0x5F], [0x60, 0xCD, 0xFF], 0.16), [0x1E, 0x57, 0x79]);
    }

    /// Every text colour against each background it is drawn on, as the window uses them.
    #[test]
    #[allow(clippy::type_complexity)] // a table written out once, read just below
    fn text_contrast_at_least_4_5() {
        for (name, p) in [("jasny", LIGHT), ("ciemny", DARK), ("szyld", SHELL)] {
            let pairs: [(&str, [u8; 3], &[(&str, [u8; 3])]); 11] = [
                ("content", p.content, &[("text", p.text), ("dim", p.dim), ("new_text", p.new_text), ("faded", p.faded), ("red", p.red), ("accent", p.accent)]),
                // "Analiza miejsca": the size on its share bar (a selected or hovered dark row gets an outline instead)
                ("content+bar", over(p.content, p.accent, 0.16), &[("text", p.text), ("dim", p.dim), ("new_text", p.new_text), ("faded", p.faded)]),
                ("sel", p.sel, &[("text", p.text), ("dim", p.dim), ("new_text", p.new_text), ("faded", p.faded), ("accent", p.accent)]),
                // also the Operacje button while hovered or open: its error text in red
                ("nav_sel", p.nav_sel, &[("text", p.text), ("dim", p.dim), ("new_text", p.new_text), ("faded", p.faded), ("red", p.red)]),
                ("pane", p.pane, &[("text", p.text), ("dim", p.dim), ("accent", p.accent), ("red", p.red), ("new_text", p.new_text)]),
                ("row_hover", p.row_hover, &[("text", p.text), ("dim", p.dim)]),
                // the status bar: the Operacje button's check mark in new_text
                ("bar", p.bar, &[("text", p.text), ("dim", p.dim), ("red", p.red), ("accent", p.accent), ("new_text", p.new_text)]),
                ("field", p.field, &[("text", p.text), ("dim", p.dim), ("red", p.red), ("new_text", p.new_text), ("warn", p.warn), ("accent", p.accent)]),
                ("accent", p.accent, &[("on_accent", p.on_accent)]),
                ("accent_hover", p.accent_hover, &[("on_accent", p.on_accent)]),
                ("accent_press", p.accent_press, &[("on_accent", p.on_accent)]),
            ];
            for (bg_name, bg, texts) in pairs {
                for &(t_name, t) in texts {
                    // the light look stays as it was, with three known shortfalls: Explorer's grey of
                    // hidden files (3.4:1 on white, 2.7:1 selected), VirusTotal's orange (4.3:1) and
                    // the accent on a selected toggle (4.47:1)
                    if name == "jasny" && (t_name == "faded" || t_name == "warn" || (t_name, bg_name) == ("accent", "sel")) {
                        continue;
                    }
                    let c = contrast(t, bg);
                    assert!(c >= 4.5, "{name}: {t_name} na {bg_name} ma {c:.2}:1");
                }
            }
        }
    }
}
