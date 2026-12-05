//! The shades of a color that Precision's tokens need, derived from one brand color (DS-02): each slot keeps the
//! brand's hue and chroma, starts at the lightness of Precision's own slot and moves away from what it sits on until
//! it reaches WCAG 2.x contrast against Precision's surfaces.

use std::fmt;

/// A color in OKLCH: lightness from 0 to 1, chroma and hue in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Oklch {
    l: f64,
    c: f64,
    h: f64,
}

impl Oklch {
    /// Parses `#rgb`, `#rrggbb` or `oklch(L C H)`, with `L` as a number or a percentage, or `None`.
    pub(super) fn parse(color: &str) -> Option<Self> {
        let color = color.trim();
        if let Some(hex) = color.strip_prefix('#') {
            return Srgb::parse(hex).map(Srgb::to_oklch);
        }
        let arguments = color.strip_prefix("oklch(")?.strip_suffix(')')?;
        let [l, c, h] = <[&str; 3]>::try_from(arguments.split_whitespace().collect::<Vec<_>>()).ok()?;
        let l = match l.strip_suffix('%') {
            Some(percent) => percent.parse::<f64>().ok()? / 100.0,
            None => l.parse().ok()?,
        };
        let c: f64 = c.parse().ok()?;
        let h: f64 = h.strip_suffix("deg").unwrap_or(h).parse().ok()?;
        ((0.0..=1.0).contains(&l) && c >= 0.0 && h.is_finite()).then_some(Self { l, c, h })
    }

    /// The nearest sRGB color: chroma is lowered until the color fits sRGB, keeping lightness and hue.
    fn to_srgb(self) -> Srgb {
        if let Some(rgb) = self.linear_rgb() {
            return Srgb::from_linear(rgb);
        }
        let (mut inside, mut outside) = (0.0, self.c);
        for _ in 0..24 {
            let c = (inside + outside) / 2.0;
            if (Self { c, ..self }).linear_rgb().is_some() {
                inside = c;
            } else {
                outside = c;
            }
        }
        Srgb::from_linear(Self { c: inside, ..self }.linear_rgb().unwrap_or([self.l; 3]))
    }

    /// The color in linear sRGB, or `None` outside sRGB (Björn Ottosson's OKLab matrices).
    fn linear_rgb(self) -> Option<[f64; 3]> {
        let (a, b) = (self.c * self.h.to_radians().cos(), self.c * self.h.to_radians().sin());
        let l = (self.l + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
        let m = (self.l - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
        let s = (self.l - 0.089_484_177_5 * a - 1.291_485_548 * b).powi(3);
        let rgb = [
            4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s,
            -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s,
            -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701 * s,
        ];
        rgb.iter()
            .all(|channel| (-1e-4..=1.0 + 1e-4).contains(channel))
            .then_some(rgb)
    }
}

/// An sRGB color of 8-bit channels, as the stylesheet gets it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Srgb([u8; 3]);

impl Srgb {
    const WHITE: Self = Self([255, 255, 255]);

    fn parse(hex: &str) -> Option<Self> {
        let digits: Vec<u8> = hex
            .chars()
            .map(|digit| digit.to_digit(16).map(|value| value as u8))
            .collect::<Option<_>>()?;
        match digits[..] {
            [r, g, b] => Some(Self([r * 17, g * 17, b * 17])),
            [r1, r2, g1, g2, b1, b2] => Some(Self([r1 * 16 + r2, g1 * 16 + g2, b1 * 16 + b2])),
            _ => None,
        }
    }

    fn from_linear(rgb: [f64; 3]) -> Self {
        Self(rgb.map(|channel| {
            let channel = channel.clamp(0.0, 1.0);
            let gamma = if channel <= 0.003_130_8 {
                12.92 * channel
            } else {
                1.055 * channel.powf(1.0 / 2.4) - 0.055
            };
            (gamma * 255.0).round() as u8
        }))
    }

    fn linear(self) -> [f64; 3] {
        self.0.map(|channel| {
            let channel = f64::from(channel) / 255.0;
            if channel <= 0.040_45 {
                channel / 12.92
            } else {
                ((channel + 0.055) / 1.055).powf(2.4)
            }
        })
    }

    fn to_oklch(self) -> Oklch {
        let [r, g, b] = self.linear();
        let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
        let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
        let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
        let lightness = 0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s;
        let a = 1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s;
        let b = 0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s;
        Oklch {
            l: lightness,
            c: a.hypot(b),
            h: b.atan2(a).to_degrees().rem_euclid(360.0),
        }
    }

    /// WCAG 2.x relative luminance.
    fn luminance(self) -> f64 {
        let [r, g, b] = self.linear();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// WCAG 2.x contrast ratio between two colors.
    pub(super) fn contrast(self, other: Self) -> f64 {
        let (a, b) = (self.luminance(), other.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
}

impl fmt::Display for Srgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [r, g, b] = self.0;
        write!(f, "#{r:02x}{g:02x}{b:02x}")
    }
}

/// Precision's surfaces in one theme, and where its slots start (`docs/design/directions/precision.md`).
struct Theme {
    /// The background, inset, card and popover surfaces.
    surfaces: [Srgb; 4],
    /// The near-black text that a light solid takes instead of white.
    dark_text: Srgb,
    /// Whether text, rings and chart marks get lighter to stand out, as they do on dark surfaces.
    is_dark: bool,
    solid: fn(f64) -> f64,
    subtle: (f64, f64, f64),
    text: (f64, f64),
    ring: (f64, f64),
    chart: (f64, f64),
}

const LIGHT: Theme = Theme {
    surfaces: [
        Srgb([0xf8, 0xf9, 0xfb]),
        Srgb([0xf2, 0xf4, 0xf6]),
        Srgb::WHITE,
        Srgb::WHITE,
    ],
    dark_text: Srgb([0x17, 0x19, 0x1f]),
    is_dark: false,
    solid: |l| l.clamp(0.45, 0.8),
    subtle: (0.96, 0.2, 0.04),
    text: (0.5, 0.2),
    ring: (0.55, 0.19),
    chart: (0.53, 0.19),
};

const DARK: Theme = Theme {
    surfaces: [
        Srgb([0x0d, 0x0e, 0x11]),
        Srgb([0x12, 0x13, 0x15]),
        Srgb([0x16, 0x17, 0x1a]),
        Srgb([0x1c, 0x1e, 0x21]),
    ],
    dark_text: Srgb([0x0d, 0x0e, 0x11]),
    is_dark: true,
    solid: |l| (l + 0.06).clamp(0.5, 0.85),
    subtle: (0.27, 0.25, 0.05),
    text: (0.78, 0.14),
    ring: (0.7, 0.15),
    chart: (0.66, 0.17),
};

/// A color's slots in one theme: its solid, the text on it, its hover, its subtle background and its text on a surface
/// or the subtle, with the focus ring and the chart mark that the primary color gives too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Shades {
    pub(super) solid: Srgb,
    pub(super) foreground: Srgb,
    pub(super) hover: Srgb,
    pub(super) subtle: Srgb,
    pub(super) text: Srgb,
    pub(super) ring: Srgb,
    pub(super) chart: Srgb,
}

/// A color's shades in the light and the dark theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Palette {
    pub(super) light: Shades,
    pub(super) dark: Shades,
}

impl Palette {
    pub(super) fn derive(brand: Oklch) -> Self {
        Self {
            light: shades(brand, &LIGHT),
            dark: shades(brand, &DARK),
        }
    }
}

fn shades(brand: Oklch, theme: &Theme) -> Shades {
    let Oklch { c, h, .. } = brand;
    let start = (theme.solid)(brand.l);
    let first = Oklch { l: start, c, h }.to_srgb();
    let foreground = if Srgb::WHITE.contrast(first) >= theme.dark_text.contrast(first) {
        Srgb::WHITE
    } else {
        theme.dark_text
    };
    // A solid under white text darkens until the text reads, and one under dark text lightens.
    let away = foreground != Srgb::WHITE;
    let (solid_l, solid) = fit(Oklch { l: start, c, h }, away, &[foreground], 4.5);
    let hover_l = if away { solid_l + 0.05 } else { solid_l - 0.05 };
    let (_, hover) = fit(Oklch { l: hover_l, c, h }, away, &[foreground], 4.5);
    let (subtle_l, scale, most) = theme.subtle;
    let subtle = Oklch {
        l: subtle_l,
        c: (c * scale).min(most),
        h,
    }
    .to_srgb();
    let mut behind_text = theme.surfaces.to_vec();
    behind_text.push(subtle);
    let shade = |(l, most): (f64, f64)| Oklch { l, c: c.min(most), h };
    let (_, text) = fit(shade(theme.text), theme.is_dark, &behind_text, 4.5);
    let (_, ring) = fit(shade(theme.ring), theme.is_dark, &behind_text, 3.0);
    let (_, chart) = fit(shade(theme.chart), theme.is_dark, &theme.surfaces, 3.0);
    Shades {
        solid,
        foreground,
        hover,
        subtle,
        text,
        ring,
        chart,
    }
}

/// `color`, moved lighter or darker in steps of 0.005 lightness until it has `ratio` against each of `backgrounds`,
/// with the lightness it ends at.
fn fit(mut color: Oklch, lighter: bool, backgrounds: &[Srgb], ratio: f64) -> (f64, Srgb) {
    color.l = color.l.clamp(0.0, 1.0);
    loop {
        let srgb = color.to_srgb();
        let at_end = if lighter { color.l >= 1.0 } else { color.l <= 0.0 };
        if at_end || backgrounds.iter().all(|background| srgb.contrast(*background) >= ratio) {
            return (color.l, srgb);
        }
        color.l = (color.l + if lighter { 0.005 } else { -0.005 }).clamp(0.0, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(color: &str) -> Srgb {
        Srgb::parse(color.trim_start_matches('#')).unwrap()
    }

    #[test]
    fn colors_parse_as_hex_or_oklch() {
        let cobalt = Oklch::parse("#3654d5").unwrap();
        assert!((cobalt.l - 0.505).abs() < 0.005 && (cobalt.c - 0.2).abs() < 0.01 && (cobalt.h - 268.0).abs() < 1.0);
        assert_eq!(Oklch::parse("#fff").unwrap().to_srgb(), Srgb::WHITE);
        assert_eq!(Oklch::parse("oklch(0.505 0.2 268)").unwrap().to_srgb(), hex("#3654d5"));
        assert_eq!(
            Oklch::parse("oklch(50.5% 0.2 268deg)"),
            Oklch::parse("oklch(0.505 0.2 268)")
        );
        for invalid in [
            "",
            "red",
            "#12345",
            "#gggggg",
            "oklch(0.5 0.2)",
            "oklch(2 0.1 30)",
            "rgb(0 0 0)",
        ] {
            assert_eq!(Oklch::parse(invalid), None, "{invalid}");
        }
    }

    #[test]
    fn contrast_follows_wcag() {
        assert!((Srgb::WHITE.contrast(Srgb([0, 0, 0])) - 21.0).abs() < 1e-9);
        // The brief's primary foreground on Forge cobalt.
        assert!((hex("#fbfcfe").contrast(hex("#3654d5")) - 6.04).abs() < 0.01);
    }

    #[test]
    fn a_color_out_of_srgb_keeps_its_lightness_and_hue() {
        let srgb = Oklch {
            l: 0.7,
            c: 0.4,
            h: 150.0,
        }
        .to_srgb();
        let back = srgb.to_oklch();
        assert!((back.l - 0.7).abs() < 0.01 && (back.h - 150.0).abs() < 2.0 && back.c < 0.4);
    }

    #[test]
    fn forge_cobalt_derives_close_to_the_brief() {
        let Palette { light, dark } = Palette::derive(Oklch::parse("#3654d5").unwrap());
        assert_eq!(light.solid, hex("#3654d5"));
        assert_eq!(light.foreground, Srgb::WHITE);
        assert_eq!(dark.foreground, Srgb::WHITE);
        let near = |a: Srgb, b: &str| (a.to_oklch().l - hex(b).to_oklch().l).abs() < 0.03;
        assert!(near(dark.solid, "#4366e8") && near(light.text, "#324fcf") && near(dark.text, "#90aefe"));
        assert!(near(light.subtle, "#ebf0fd") && near(dark.subtle, "#18213b"));
    }

    #[test]
    fn every_brand_color_derives_shades_that_pass() {
        for brand in [
            "#3654d5", "#facc15", "#16a34a", "#dc2626", "#0891b2", "#9333ea", "#888888", "#f5f5f5", "#111111",
            "#ff00ff", "#00ff00",
        ] {
            let palette = Palette::derive(Oklch::parse(brand).unwrap());
            for (theme, shades) in [(&LIGHT, palette.light), (&DARK, palette.dark)] {
                let pass = |foreground: Srgb, background: Srgb, ratio: f64| {
                    let contrast = foreground.contrast(background);
                    assert!(
                        contrast >= ratio,
                        "{brand}: {foreground} on {background} is {contrast:.2}"
                    );
                };
                pass(shades.foreground, shades.solid, 4.5);
                pass(shades.foreground, shades.hover, 4.5);
                pass(shades.text, shades.subtle, 4.5);
                pass(shades.ring, shades.subtle, 3.0);
                for surface in theme.surfaces {
                    pass(shades.text, surface, 4.5);
                    pass(shades.ring, surface, 3.0);
                    pass(shades.chart, surface, 3.0);
                }
            }
        }
    }
}
