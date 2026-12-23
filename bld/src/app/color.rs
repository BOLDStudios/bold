// Colors for themes: reading them, mixing them, and measuring whether text
// in one can be read on another.

pub type Rgb = (u8, u8, u8);

/// "#7c5cff" or "#75f".
pub fn parse(s: &str) -> Option<Rgb> {
    let h = s.strip_prefix('#')?;
    if !h.is_ascii() {
        return None;
    }
    let at = |i: usize, n: usize| u8::from_str_radix(&h[i..i + n], 16).ok();
    match h.len() {
        3 => Some((at(0, 1)? * 17, at(1, 1)? * 17, at(2, 1)? * 17)),
        6 => Some((at(0, 2)?, at(2, 2)?, at(4, 2)?)),
        _ => None,
    }
}

pub fn hex((r, g, b): Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", r, g, b)
}

/// `amount` of the way from a to b, between 0 and 1.
pub fn mix(a: Rgb, b: Rgb, amount: f64) -> Rgb {
    let m = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * amount).round() as u8;
    (m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

fn luminance((r, g, b): Rgb) -> f64 {
    let c = |v: u8| {
        let v = v as f64 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * c(r) + 0.7152 * c(g) + 0.0722 * c(b)
}

/// The WCAG contrast ratio, from 1 (identical) to 21 (black on white).
pub fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}
