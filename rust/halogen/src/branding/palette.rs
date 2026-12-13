//! The shades of a color that the panel's tokens need, derived from one brand color (DS-02): each slot keeps the
//! brand's hue and its chroma up to the slot's limit, softer for the dark theme's solid and hover, starts at the
//! lightness of the default theme's own slot and moves away from what it sits on until it reaches WCAG 2.x contrast
//! against the theme's surfaces. `csscolorparser` reads the brand color and `palette` does the color science; this
//! module holds only Halogen's policy.

use palette::color_difference::Wcag21RelativeContrast;
use palette::convert::FromColorUnclamped;
use palette::{Clamp, IsWithinBounds, LinSrgb, Oklch, Srgb};

/// An sRGB color of 8-bit channels, as the stylesheet gets it.
pub(super) type Rgb = Srgb<u8>;

const WHITE: Rgb = Rgb::new(255, 255, 255);

/// The opacity at which the registry's controls draw their focus ring (`ring-ring/50`). The ring is what shows the focus
/// of a control without a border, such as a toggle, or whose border another state colors, such as a pressed toggle or an
/// outlined button in dark mode, so it holds its contrast at that opacity.
const RING_OPACITY: f64 = 0.5;

/// The brand color that `color` names in CSS, such as `#1447e6`, `royalblue`, `rgb(20 71 230)` or
/// `oklch(0.505 0.2 268)`, or `None` when it isn't a CSS color or isn't opaque.
pub(super) fn parse(color: &str) -> Option<Oklch<f64>> {
    let color = csscolorparser::parse(color).ok().filter(|color| color.a >= 1.0)?;
    // The linear channels stay unclamped, so that a color outside sRGB keeps its lightness and hue until `to_rgb`.
    let [r, g, b, _] = color.to_linear_rgba();
    Some(Oklch::from_color_unclamped(LinSrgb::new(r, g, b).into_format::<f64>()))
}

/// The nearest sRGB color: chroma is lowered until the color fits sRGB, keeping lightness and hue.
fn to_rgb(color: Oklch<f64>) -> Rgb {
    let srgb = |chroma| Srgb::<f64>::from_color_unclamped(Oklch { chroma, ..color });
    let mut chroma = color.chroma;
    if !srgb(chroma).is_within_bounds() {
        let (mut inside, mut outside) = (0.0, chroma);
        for _ in 0..24 {
            let middle = (inside + outside) / 2.0;
            if srgb(middle).is_within_bounds() {
                inside = middle;
            } else {
                outside = middle;
            }
        }
        chroma = inside;
    }
    srgb(chroma).clamp().into_format()
}

/// The WCAG 2.x contrast ratio between two colors.
fn contrast(a: Rgb, b: Rgb) -> f64 {
    a.into_format::<f64>().relative_contrast(b.into_format())
}

/// The default theme's surfaces in light or dark mode (`@halogenhq/core`'s `css/tokens.css`), and where its slots start.
struct Theme {
    /// The background, inset, card and popover surfaces.
    surfaces: [Rgb; 4],
    /// The near-black text that a light solid takes instead of white.
    dark_text: Rgb,
    /// Whether text, rings and chart marks get lighter to stand out, as they do on dark surfaces.
    is_dark: bool,
    solid: fn(f64) -> f64,
    /// The share of the brand's chroma that the solid and its hover keep: dark surfaces soften it, so that a large fill
    /// doesn't glare.
    solid_chroma: f64,
    subtle: (f64, f64, f64),
    text: (f64, f64),
    ring: (f64, f64),
    chart: (f64, f64),
}

const LIGHT: Theme = Theme {
    surfaces: [Rgb::new(0xf8, 0xf9, 0xfb), Rgb::new(0xf2, 0xf4, 0xf6), WHITE, WHITE],
    dark_text: Rgb::new(0x12, 0x14, 0x18),
    is_dark: false,
    solid: |l| l.clamp(0.45, 0.8),
    solid_chroma: 1.0,
    subtle: (0.96, 0.2, 0.04),
    text: (0.5, 0.2),
    ring: (0.55, 0.19),
    chart: (0.53, 0.19),
};

const DARK: Theme = Theme {
    surfaces: [
        Rgb::new(0x0d, 0x0e, 0x11),
        Rgb::new(0x12, 0x14, 0x17),
        Rgb::new(0x19, 0x1a, 0x1d),
        Rgb::new(0x1f, 0x20, 0x23),
    ],
    dark_text: Rgb::new(0x0d, 0x0e, 0x11),
    is_dark: true,
    solid: |l| (l + 0.06).clamp(0.5, 0.85),
    solid_chroma: 0.85,
    subtle: (0.27, 0.25, 0.05),
    text: (0.78, 0.14),
    ring: (0.7, 0.15),
    chart: (0.66, 0.17),
};

/// A color's slots in one theme: its solid, the text on it, its hover, its subtle background and its text on a surface
/// or the subtle, with the focus ring and the chart mark that the primary color gives too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Shades {
    pub(super) solid: Rgb,
    pub(super) foreground: Rgb,
    pub(super) hover: Rgb,
    pub(super) subtle: Rgb,
    pub(super) text: Rgb,
    pub(super) ring: Rgb,
    pub(super) chart: Rgb,
}

/// A color's shades in the light and the dark theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Palette {
    pub(super) light: Shades,
    pub(super) dark: Shades,
}

impl Palette {
    pub(super) fn derive(brand: Oklch<f64>) -> Self {
        Self {
            light: shades(brand, &LIGHT),
            dark: shades(brand, &DARK),
        }
    }
}

fn shades(brand: Oklch<f64>, theme: &Theme) -> Shades {
    let at = |l, chroma| Oklch { l, chroma, ..brand };
    let solid_chroma = brand.chroma * theme.solid_chroma;
    let start = at((theme.solid)(brand.l), solid_chroma);
    let first = to_rgb(start);
    let foreground = if contrast(WHITE, first) >= contrast(theme.dark_text, first) {
        WHITE
    } else {
        theme.dark_text
    };
    // A solid under white text darkens until the text reads, and one under dark text lightens.
    let away = foreground != WHITE;
    let (solid_l, solid) = fit(start, away, &[foreground], 4.5, 1.0);
    let hover_l = if away { solid_l + 0.05 } else { solid_l - 0.05 };
    let (_, hover) = fit(at(hover_l, solid_chroma), away, &[foreground], 4.5, 1.0);
    let (subtle_l, scale, most) = theme.subtle;
    let subtle = to_rgb(at(subtle_l, (brand.chroma * scale).min(most)));
    let mut behind_text = theme.surfaces.to_vec();
    behind_text.push(subtle);
    let shade = |(l, most): (f64, f64)| at(l, brand.chroma.min(most));
    let (_, text) = fit(shade(theme.text), theme.is_dark, &behind_text, 4.5, 1.0);
    let (_, ring) = fit(shade(theme.ring), theme.is_dark, &behind_text, 3.0, RING_OPACITY);
    let (_, chart) = fit(shade(theme.chart), theme.is_dark, &theme.surfaces, 3.0, 1.0);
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

/// `color` drawn at `opacity` over `background`, blended in sRGB as the browser composites it.
fn over(color: Rgb, background: Rgb, opacity: f64) -> Rgb {
    let mix = |top: u8, below: u8| (f64::from(top) * opacity + f64::from(below) * (1.0 - opacity)).round() as u8;
    Rgb::new(
        mix(color.red, background.red),
        mix(color.green, background.green),
        mix(color.blue, background.blue),
    )
}

/// `color`, moved lighter or darker in steps of 0.005 lightness until, drawn at `opacity`, it has `ratio` against each
/// of `backgrounds`, with the lightness it ends at.
fn fit(mut color: Oklch<f64>, lighter: bool, backgrounds: &[Rgb], ratio: f64, opacity: f64) -> (f64, Rgb) {
    color.l = color.l.clamp(0.0, 1.0);
    loop {
        let rgb = to_rgb(color);
        let at_end = if lighter { color.l >= 1.0 } else { color.l <= 0.0 };
        if at_end
            || backgrounds
                .iter()
                .all(|background| contrast(over(rgb, *background, opacity), *background) >= ratio)
        {
            return (color.l, rgb);
        }
        color.l = (color.l + if lighter { 0.005 } else { -0.005 }).clamp(0.0, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use palette::FromColor;

    use super::*;

    fn rgb(color: &str) -> Rgb {
        to_rgb(parse(color).unwrap())
    }

    fn oklch(color: Rgb) -> Oklch<f64> {
        Oklch::from_color(color.into_format::<f64>())
    }

    #[test]
    fn colors_parse_as_any_opaque_css_color() {
        let cobalt = parse("#3654d5").unwrap();
        let hue = cobalt.hue.into_positive_degrees();
        assert!((cobalt.l - 0.505).abs() < 0.005 && (cobalt.chroma - 0.2).abs() < 0.01 && (hue - 268.0).abs() < 1.0);
        assert_eq!(rgb("#fff"), WHITE);
        assert_eq!(rgb("white"), WHITE);
        for cobalt in [
            "oklch(0.505 0.2 268)",
            "oklch(50.5% 0.2 268deg)",
            "rgb(54 84 213)",
            "rgb(54, 84, 213)",
        ] {
            assert_eq!(rgb(cobalt), Rgb::new(0x36, 0x54, 0xd5), "{cobalt}");
        }
        assert_eq!(rgb("RebeccaPurple"), Rgb::new(0x66, 0x33, 0x99));
        assert_eq!(rgb("hsl(270 50% 40%)"), Rgb::new(0x66, 0x33, 0x99));
        for invalid in [
            "",
            "cobalt",
            "#12345",
            "#gggggg",
            "oklch(0.5 0.2)",
            "transparent",
            "#3654d580",
            "rgb(54 84 213 / 50%)",
        ] {
            assert_eq!(parse(invalid), None, "{invalid}");
        }
    }

    #[test]
    fn contrast_follows_wcag() {
        assert!((contrast(WHITE, Rgb::new(0, 0, 0)) - 21.0).abs() < 1e-9);
        // The brief's primary foreground on Forge cobalt.
        assert!((contrast(rgb("#fbfcfe"), rgb("#3654d5")) - 6.04).abs() < 0.01);
    }

    #[test]
    fn a_color_out_of_srgb_keeps_its_lightness_and_hue() {
        for color in ["oklch(0.7 0.4 150)", "color(display-p3 0 1 0)"] {
            let brand = parse(color).unwrap();
            let back = oklch(to_rgb(brand));
            let hue = (back.hue - brand.hue).into_degrees();
            assert!(
                (back.l - brand.l).abs() < 0.01 && hue.abs() < 2.0 && back.chroma < brand.chroma,
                "{color}: {back:?}"
            );
        }
    }

    // The default cobalt and The Forge's blue, as `go/branding_palette_test.go` derives them: solid, foreground, hover,
    // subtle, text, ring and chart, in light and dark mode.
    const SHADES: [(&str, [&str; 7], [&str; 7]); 2] = [
        (
            "#3654d5",
            [
                "#3654d5", "#ffffff", "#2a44c4", "#ecf2ff", "#3552d3", "#141a94", "#3e5ed8",
            ],
            [
                "#4c6cd9", "#ffffff", "#3f5dc8", "#1c253f", "#99b5ff", "#9bb6ff", "#668af9",
            ],
        ),
        (
            "#1447e6",
            [
                "#1447e6", "#ffffff", "#0834d4", "#ebf2ff", "#2655d3", "#032096", "#3261d8",
            ],
            [
                "#3164e7", "#ffffff", "#2353d6", "#1a263f", "#94b6ff", "#96b8ff", "#5d8cf9",
            ],
        ),
    ];

    #[test]
    fn both_editions_derive_the_same_shades() {
        for (brand, light, dark) in SHADES {
            let palette = Palette::derive(parse(brand).unwrap());
            for (mode, shades, expected) in [("light", palette.light, light), ("dark", palette.dark, dark)] {
                let derived = [
                    shades.solid,
                    shades.foreground,
                    shades.hover,
                    shades.subtle,
                    shades.text,
                    shades.ring,
                    shades.chart,
                ];
                for (shade, expected) in derived.into_iter().zip(expected) {
                    assert_eq!(shade, rgb(expected), "{brand} in {mode} mode");
                }
            }
        }
    }

    #[test]
    fn a_dark_solid_is_softer_than_the_light_one() {
        for brand in ["#3654d5", "#1447e6", "#16a34a", "#dc2626", "#9333ea"] {
            let Palette { light, dark } = Palette::derive(parse(brand).unwrap());
            assert!(oklch(dark.solid).chroma < oklch(light.solid).chroma, "{brand}");
            assert!(oklch(dark.hover).chroma < oklch(light.hover).chroma, "{brand}");
        }
    }

    #[test]
    fn every_brand_color_derives_shades_that_pass() {
        for brand in [
            "#3654d5",
            "#facc15",
            "#16a34a",
            "#dc2626",
            "#0891b2",
            "#9333ea",
            "#888888",
            "#f5f5f5",
            "#111111",
            "#ff00ff",
            "#00ff00",
            "gold",
            "oklch(0.7 0.4 150)",
        ] {
            let palette = Palette::derive(parse(brand).unwrap());
            for (theme, shades) in [(&LIGHT, palette.light), (&DARK, palette.dark)] {
                let pass = |foreground: Rgb, background: Rgb, ratio: f64| {
                    let contrast = contrast(foreground, background);
                    assert!(
                        contrast >= ratio,
                        "{brand}: #{foreground:x} on #{background:x} is {contrast:.2}"
                    );
                };
                pass(shades.foreground, shades.solid, 4.5);
                pass(shades.foreground, shades.hover, 4.5);
                pass(shades.text, shades.subtle, 4.5);
                pass(over(shades.ring, shades.subtle, RING_OPACITY), shades.subtle, 3.0);
                for surface in theme.surfaces {
                    pass(shades.text, surface, 4.5);
                    pass(over(shades.ring, surface, RING_OPACITY), surface, 3.0);
                    pass(shades.chart, surface, 3.0);
                }
            }
        }
    }
}
