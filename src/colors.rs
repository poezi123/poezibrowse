// Only typed RGB values are interpolated into GTK and internal-page CSS.
use std::fmt;
use crate::config::{Config, Design};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rgb(u8, u8, u8);

impl Rgb {
    const WHITE: Self = Self(255,255,255);
    const BLACK: Self = Self(0,0,0);

    fn parse(value: &str) -> Option<Self> {
        let hex = value.strip_prefix('#')?;
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) { return None; }
        let v = u32::from_str_radix(hex, 16).ok()?;
        Some(Self((v >> 16) as u8, (v >> 8) as u8, v as u8))
    }

    pub fn components(self) -> (f64, f64, f64) {
        (self.0 as f64 / 255., self.1 as f64 / 255., self.2 as f64 / 255.)
    }

    fn luminance(self) -> f64 {
        let linear = |v: f64| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
        let (r,g,b) = self.components();
        0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
    }

    fn contrast(self, other: Self) -> f64 {
        let a = self.luminance() + 0.05;
        let b = other.luminance() + 0.05;
        a.max(b) / a.min(b)
    }

    fn ink(self) -> Self {
        if self.luminance() > 0.179 { Self::BLACK } else { Self::WHITE }
    }

    fn mix(self, other: Self, percent: u32) -> Self {
        let blend = |x: u8, y: u8| ((x as u32 * (100-percent) + y as u32 * percent + 50)/100) as u8;
        Self(blend(self.0, other.0), blend(self.1, other.1), blend(self.2, other.2))
    }

    fn readable(self, bg: Self) -> Self {
        let ink = bg.ink();
        (0..=10).map(|i| self.mix(ink, 10*i)).find(|c| c.contrast(bg) >= 4.5).unwrap_or(ink)
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Palette {
    pub accent: Rgb,
    pub bars: Rgb,
    pub start: Rgb,
}

pub const PRESETS: [(&str, &str); 6] = [
    ("Ozean", "#52d7ff #102940 #081829"),
    ("Minze", "#56edbd #10352f #071e1c"),
    ("Flieder", "#8354cb #eee7ff #faf6ff"),
    ("Sonnenrot", "#ff8e83 #421929 #240f20"),
    ("Sand", "#a14c13 #f9e8cc #fff8e9"),
    ("Graphit", "#dedee5 #242429 #121216"),
];

impl Palette {
    pub fn parse(raw: &str) -> Option<Self> {
        let mut parts = raw.split_ascii_whitespace();
        let accent = Rgb::parse(parts.next()?)?;
        let bars = Rgb::parse(parts.next()?)?;
        let start = Rgb::parse(parts.next()?)?;
        parts.next().is_none().then_some(Self { accent, bars, start })
    }

    pub fn values(self) -> String {
        format!("{} {} {}", self.accent, self.bars, self.start)
    }

    pub fn sample(design: Design) -> Self {
        let raw = match design {
            Design::Compact => "#8dceff #222632 #0e1320",
            Design::Glass => "#d1b3ff #24183e #110d28",
            Design::Side => "#145d48 #e3eae4 #d1e9e9",
            Design::Mix => "#b9a2ff #201d30 #19162b",
            Design::Classic => "#0e9c92 #0b0e14 #f6f7f9",
        };
        Self::parse(raw).unwrap()
    }

    pub fn start_css(self, wallpaper: bool) -> String {
        let base = self.start;
        let accent = self.accent;
        let text = if wallpaper { Rgb::WHITE } else { base.ink() };
        let link = accent.readable(if wallpaper { Rgb::BLACK } else { base });
        if wallpaper {
            return format!("body.wall,body.pc.wall {{ --accent:{link}; }} body.wall .tile:hover {{border-color:{accent}}}");
        }
        let field = base.mix(text, 7);
        let label = field.ink();
        let line = base.mix(text, 24);
        format!(r#"
            body,body.pc,body.pc.side,body.pc.glass,body.pc.mix {{
                --bg:{base}; --fg:{text}; --card:{field}; --line:{line}; --accent:{link};
                --field:{field}; --dim:{label}; --muted:{text}; --stroke:{line}; --tile:{field};
                background:{base}; color:{text};
            }}
            body.pc .landscape {{opacity:.29;}}
            body.pc.side .landscape {{opacity:.18;}}
            body.pc .logo, body h1 .logo {{color:{text};}}
            body form.search input, body.pc form.search input, body .tile, body.pc .tiles .tile,
            body.pc .tiles .tile:hover, body.pc a.corner,body:not(.wall) a.corner {{
                color:{label} !important; background:{field}; border-color:{line};
            }}
            body form.search input::placeholder,body.pc form.search input::placeholder {{color:{label}; opacity:.72;}}
            body.pc .tiles .tile:hover,body .tile:hover,body form.search input:focus,body.pc form.search input:focus {{
                border-color:{accent}; box-shadow:0 0 0 3px {accent}40;
            }}
            body.pc.glass .avatar {{box-shadow:0 0 0 4px {accent}40;}}
        "#)
    }

    fn native_css(self) -> String {
        let base = self.bars;
        let fg = base.ink();
        let accent = self.accent;
        let accent_text = accent.ink();
        let field = base.mix(fg, 9);
        let field_text = field.ink();
        let ring = accent.readable(base);
        let shade = base.mix(accent, 8);
        let icon_pad = if fg == Rgb::BLACK { "#283042" } else { "transparent" };
        format!(r#"
        window.poezi headerbar.poezi, window.poezi headerbar.tab-top,
        window.poezi .tab-strip, window.poezi .favorites-bar,
        window.poezi .sidebar, window.poezi .pc-rail {{
            background:{base}; color:{fg}; border-color:alpha({fg},.14);
        }}
        window.poezi.glass headerbar.tab-top {{ background:linear-gradient(115deg,{shade},{base}); }}
        window.poezi .tab-top .tab-strip {{ background:transparent; }}
        window.poezi .sidebar separator {{ background:alpha({fg},.16); }}
        window.poezi .tab-strip button.new-tab, window.poezi .tab-chip,
        window.poezi .favorites-bar button.favorite, window.poezi .favorites-hint,
        window.poezi headerbar.poezi button, window.poezi headerbar.tab-top button.titlebutton,
        window.poezi .sidebar button.side-button, window.poezi .pc-rail button,
        window.poezi .pc-rail .rail-name, window.poezi .ram-label {{
            color:{fg}; text-shadow:none; -gtk-icon-shadow:none;
        }}
        window.poezi .sidebar .illustrated-icon {{ background:{icon_pad}; border-radius:8px; }}
        window.poezi headerbar.poezi button:disabled {{color:alpha({fg},.35);}}
        window.poezi .sidebar button.side-button:hover, window.poezi .favorites-bar button.favorite:hover,
        window.poezi .tab-strip button.new-tab:hover, window.poezi headerbar button:hover,
        window.poezi .pc-rail button:hover, window.poezi .tab-chip:hover {{ background:alpha({fg},.10); }}
        window.poezi headerbar button.titlebutton.close:hover {{background:#c7374b; color:white;}}
        window.poezi headerbar.poezi entry,window.poezi headerbar.poezi entry:focus,
        window.poezi headerbar.poezi .engine-badge {{
            color:{field_text}; background:{field}; border-color:alpha({fg},.22); caret-color:{field_text};
        }}
        window.poezi headerbar.poezi entry placeholder,window.poezi headerbar.poezi entry image {{color:alpha({field_text},.76);}}
        window.poezi headerbar.poezi entry:focus {{border-color:{ring}; box-shadow:0 0 0 2px alpha({accent},.30);}}
        window.poezi headerbar.poezi entry progress {{border-bottom-color:{ring};}}
        window.poezi headerbar.poezi entry selection, window.poezi .sidebar button.side-button:checked,
        window.poezi .tab-strip .tab-chip.active {{
            background:{accent}; color:{accent_text}; box-shadow:none;
        }}
        window.poezi .tab-strip .tab-chip.active button {{ color:{accent_text}; }}
        window.poezi .tab-strip .tab-chip.active.split {{ box-shadow:inset 0 -3px {accent_text}; }}
        window.poezi .tab-strip .tab-chip.active.private, window.poezi .tab-strip .tab-chip.active.tor {{
            box-shadow:inset 0 -3px #be66e7;
        }}
        "#)
    }
}

pub fn gtk_css(config: &Config) -> String {
    let ms = config.motion_ms();
    let mut css = format!("window.poezi .tab-strip .tab-chip, window.poezi .sidebar button.side-button,
        window.poezi .favorites-bar button.favorite, window.poezi headerbar.poezi entry,
        window.poezi headerbar.poezi button {{
        transition: background-color {ms}ms ease-out, color {ms}ms ease-out,
                    border-color {ms}ms ease-out, box-shadow {ms}ms ease-out; }}");
    if let Some(p) = config.palette() {
        css.push_str(&p.native_css());
    }
    css
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_three_rgb_values_are_accepted() {
        for raw in ["", "#eee #ffffff #111111", "red #446688 #992244", "#123456 #123456 #123456;",
                    "#ffffff #ffffff #ffffff anything", "#000000 #123456 #fff🟡"] {
            assert!(Palette::parse(raw).is_none());
        }
        assert_eq!(Palette::parse("#FFAA01 #000000 #ffffff").unwrap().values(), "#ffaa01 #000000 #ffffff");
    }

    #[test]
    fn presets_and_contrast() {
        for (_, raw) in PRESETS {
            let p = Palette::parse(raw).unwrap();
            assert_eq!(p.values(), raw);
            assert!(p.bars.contrast(p.bars.ink()) >= 4.5);
            assert!(p.start.contrast(p.accent.readable(p.start)) >= 4.5);
        }
        for i in 0..=255 {
            let bg = Rgb(i,i,i);
            assert!(bg.contrast(bg.ink()) >= 4.5);
            assert!(bg.contrast(bg.readable(bg)) >= 4.5);
        }
    }
}
