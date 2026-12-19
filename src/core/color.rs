//! Color math for RuneHeroUI targeting [`rune::Color`].
//!
//! HeroUI v3 defines every theme token in `oklch()` and derives hover, soft,
//! and surface-level variants with `color-mix(in oklab, ...)`.
//!
//! **Important:** [`rune::Color`] stores **linear sRGB** channels with straight
//! alpha (`r`, `g`, `b`, `a`). Every helper in this module operates directly in
//! linear sRGB / OKLab via [`rune::oklch`], [`rune::oklcha`],
//! [`Color::to_oklab`], and [`Color::from_oklab`], so there is no accidental
//! double gamma encode/decode.

use rune::Color;

/// Returns `color` with its straight alpha channel set to `alpha`.
pub fn with_alpha(color: Color, alpha: f32) -> Color {
    color.alpha(alpha)
}

/// Builds a linear sRGB [`Color`] from CSS `oklch(l c h)`.
///
/// `l` is perceptual lightness in `0.0..=1.0`, `c` is chroma, and `h` is hue
/// angle in degrees.
pub fn oklch(l: f32, c: f32, h: f32) -> Color {
    rune::oklch(l, c, h)
}

/// [`oklch`] with an explicit straight alpha channel.
pub fn oklcha(l: f32, c: f32, h: f32, alpha: f32) -> Color {
    rune::oklcha(l, c, h, alpha)
}

/// CSS `color-mix(in oklab, a (1-t), b t)`.
///
/// `t` is the weight of `b`, clamped to `0.0..=1.0`, so `t = 0.0` yields `a`
/// and `t = 1.0` yields `b`. Alpha is handled per CSS Color 4: OKLab channels
/// are premultiplied by alpha before interpolation and un-premultiplied
/// afterwards, so mixing against [`Color::TRANSPARENT`] preserves the source
/// color's hue and lightness at reduced alpha.
pub fn mix_oklab(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.0 {
        return a;
    }
    if t >= 1.0 {
        return b;
    }

    let [la, aa_lab, ba_lab, aa] = a.to_oklab();
    let [lb, ab_lab, bb_lab, ab] = b.to_oklab();

    let alpha = aa + (ab - aa) * t;
    if alpha <= f32::EPSILON {
        return Color::TRANSPARENT;
    }

    let wa = aa * (1.0 - t);
    let wb = ab * t;
    let lerp = |x: f32, y: f32| (x * wa + y * wb) / alpha;

    Color::from_oklab([
        lerp(la, lb),
        lerp(aa_lab, ab_lab),
        lerp(ba_lab, bb_lab),
        alpha,
    ])
}

/// CSS `color-mix(in oklab, color percent, transparent)` — the HeroUI `*-soft` family.
///
/// `percent` is a fraction in `0.0..=1.0` (for example `0.15` for `15%`).
pub fn soft_mix(color: Color, percent: f32) -> Color {
    mix_oklab(color, Color::TRANSPARENT, 1.0 - percent.clamp(0.0, 1.0))
}

/// Blends two colors in premultiplied linear sRGB space.
///
/// Retained for gradients and other places where perceptual OKLab mixing is not
/// wanted. Delegates to [`Color::mix_premul`] after clamping `t` to `0.0..=1.0`.
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    a.mix_premul(b, t.clamp(0.0, 1.0))
}

/// Picks [`Color::BLACK`] or [`Color::WHITE`] for maximal WCAG contrast against
/// `background`, matching `readableColor` from `color2k` as used by HeroUI.
///
/// Because [`Color`] is already stored in linear sRGB, relative luminance comes
/// directly from [`Color::luminance`] without decoding gamma again.
pub fn readable_color(background: Color) -> Color {
    let luminance = background.luminance();
    let contrast_black = (luminance + 0.05) / 0.05;
    let contrast_white = 1.05 / (luminance + 0.05);
    if contrast_white > contrast_black {
        Color::WHITE
    } else {
        Color::BLACK
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn linear_to_srgb(c: f32) -> f32 {
        let c = c.clamp(0.0, 1.0);
        if c <= 0.003_130_8 {
            c * 12.92
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        }
    }

    fn rgb8(c: Color) -> (u8, u8, u8) {
        (
            (linear_to_srgb(c.r) * 255.0).round() as u8,
            (linear_to_srgb(c.g) * 255.0).round() as u8,
            (linear_to_srgb(c.b) * 255.0).round() as u8,
        )
    }

    #[test]
    fn oklch_white_and_black() {
        assert_eq!(rgb8(oklch(1.0, 0.0, 0.0)), (255, 255, 255));
        assert_eq!(rgb8(oklch(0.0, 0.0, 0.0)), (0, 0, 0));
    }

    #[expect(
        clippy::excessive_precision,
        reason = "canonical OKLCH coordinates of the sRGB primaries kept verbatim for traceability"
    )]
    #[test]
    fn oklch_matches_srgb_primaries() {
        assert_eq!(rgb8(oklch(0.627_955, 0.257_683, 29.233_885)), (255, 0, 0));
        assert_eq!(rgb8(oklch(0.866_440, 0.294_827, 142.495_339)), (0, 255, 0));
        assert_eq!(rgb8(oklch(0.452_014, 0.313_214, 264.052_020)), (0, 0, 255));
    }

    #[test]
    fn oklcha_and_with_alpha_preserve_linear_rgb() {
        let base = oklch(0.6204, 0.195, 253.83);
        let semi = oklcha(0.6204, 0.195, 253.83, 0.35);
        assert!((semi.a - 0.35).abs() < 1e-6);
        assert!((semi.r - base.r).abs() < 1e-6);
        assert!((semi.g - base.g).abs() < 1e-6);
        assert!((semi.b - base.b).abs() < 1e-6);

        let adjusted = with_alpha(base, 0.2);
        assert!((adjusted.a - 0.2).abs() < 1e-6);
        assert!((adjusted.r - base.r).abs() < 1e-6);
        assert!((adjusted.g - base.g).abs() < 1e-6);
        assert!((adjusted.b - base.b).abs() < 1e-6);
    }

    #[test]
    fn soft_mix_keeps_oklab_coordinates_and_scales_alpha() {
        let accent = oklch(0.6204, 0.195, 253.83);
        let soft = soft_mix(accent, 0.15);
        let [la, aa, ba, _] = accent.to_oklab();
        let [ls, a_s, bs, alpha_s] = soft.to_oklab();
        assert!((alpha_s - 0.15).abs() < 1e-5, "alpha was {alpha_s}");
        assert!((ls - la).abs() < 1e-4, "L shifted: {la} -> {ls}");
        assert!((a_s - aa).abs() < 1e-4, "a shifted: {aa} -> {a_s}");
        assert!((bs - ba).abs() < 1e-4, "b shifted: {ba} -> {bs}");

        let translucent = with_alpha(accent, 0.5);
        let softer = soft_mix(translucent, 0.4);
        assert!((softer.a - 0.2).abs() < 1e-5);
        assert_eq!(soft_mix(accent, 0.0), Color::TRANSPARENT);
        assert_eq!(soft_mix(accent, 1.0), accent);
    }

    #[test]
    fn mix_oklab_handles_endpoints_and_premultiplied_alpha() {
        let a = oklch(0.62, 0.19, 253.0);
        let b = oklch(0.73, 0.19, 150.0);
        assert_eq!(mix_oklab(a, b, 0.0), a);
        assert_eq!(mix_oklab(a, b, 1.0), b);
        assert_eq!(mix_oklab(a, b, -0.5), a);
        assert_eq!(mix_oklab(a, b, 1.5), b);

        // Mixing two fully transparent colors returns TRANSPARENT.
        assert_eq!(
            mix_oklab(Color::TRANSPARENT, with_alpha(a, 0.0), 0.5),
            Color::TRANSPARENT
        );

        // Unequal alphas weight OKLab channels by alpha (CSS Color 4 premultiplied interpolation).
        let semi_a = with_alpha(a, 0.5);
        let opaque_b = with_alpha(b, 1.0);
        let mid = mix_oklab(semi_a, opaque_b, 0.5);
        let [la, aa_l, ba_l, _] = semi_a.to_oklab();
        let [lb, ab_l, bb_l, _] = opaque_b.to_oklab();
        let expected_alpha = 0.75;
        let expected = Color::from_oklab([
            (la * 0.25 + lb * 0.5) / expected_alpha,
            (aa_l * 0.25 + ab_l * 0.5) / expected_alpha,
            (ba_l * 0.25 + bb_l * 0.5) / expected_alpha,
            expected_alpha,
        ]);
        assert!((mid.a - expected_alpha).abs() < 1e-5);
        assert!((mid.r - expected.r).abs() < 1e-4);
        assert!((mid.g - expected.g).abs() < 1e-4);
        assert!((mid.b - expected.b).abs() < 1e-4);
    }

    #[test]
    fn mix_uses_premultiplied_linear_srgb() {
        let white = Color::WHITE;
        let half = mix(white, Color::TRANSPARENT, 0.5);
        assert!((half.r - 1.0).abs() < 1e-6);
        assert!((half.g - 1.0).abs() < 1e-6);
        assert!((half.b - 1.0).abs() < 1e-6);
        assert!((half.a - 0.5).abs() < 1e-6);
        assert_eq!(mix(Color::BLACK, Color::WHITE, -1.0), Color::BLACK);
        assert_eq!(mix(Color::BLACK, Color::WHITE, 2.0), Color::WHITE);
    }

    #[test]
    fn readable_color_uses_linear_luminance() {
        assert_eq!(readable_color(Color::WHITE), Color::BLACK);
        assert_eq!(readable_color(Color::BLACK), Color::WHITE);
        // Linear 0.18 mid-gray: contrast vs white = 1.05 / 0.23 = 4.565, vs black = 0.23 / 0.05 = 4.6.
        // If luminance were mistakenly double-decoded, mid-gray would look much darker (~0.027) and pick white.
        let mid_gray = Color {
            r: 0.18,
            g: 0.18,
            b: 0.18,
            a: 1.0,
        };
        assert_eq!(readable_color(mid_gray), Color::BLACK);
    }
}
