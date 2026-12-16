//! Seules les valeurs proposées par l’éditeur peuvent atteindre Writer.
//! Ne jamais recopier une déclaration CSS complète depuis la fenêtre.
use std::borrow::Cow;

fn color(raw: &str) -> Option<String> {
    if let Some(hex) = raw.strip_prefix('#') {
        return (hex.len() == 6 && hex.bytes().all(|c| c.is_ascii_hexdigit()))
            .then(|| format!("#{hex}"));
    }
    let mut parts = raw.strip_prefix("rgb(")?.strip_suffix(')')?.split(',');
    let mut channel = || parts.next()?.trim().parse::<u8>().ok();
    let (r, g, b) = (channel()?, channel()?, channel()?);
    parts
        .next()
        .is_none()
        .then(|| format!("#{r:02x}{g:02x}{b:02x}"))
}

fn property(name: &str, value: &str) -> Option<String> {
    match name {
        "color" | "background-color" => color(value),
        "font-family" => {
            let face = value.trim_matches(['\'', '"']);
            matches!(
                face,
                "Arial" | "Georgia" | "Times New Roman" | "Verdana" | "monospace"
            )
            .then(|| face.to_string())
        }
        "font-size" => {
            let n = value.strip_suffix("pt")?.parse::<u8>().ok()?;
            (8..=72).contains(&n).then(|| format!("{n}pt"))
        }
        "text-align" if matches!(value, "left" | "right" | "center" | "justify") => {
            Some(value.into())
        }
        "line-height" => match value {
            "1" => Some("100%".into()),
            "1.25" => Some("125%".into()),
            "1.5" => Some("150%".into()),
            "1.75" => Some("175%".into()),
            "2" => Some("200%".into()),
            _ => None,
        },
        _ => None,
    }
}

pub fn filter<'a>(tag: &str, attr: &str, raw: &'a str) -> Option<Cow<'a, str>> {
    match (tag, attr) {
        ("td" | "th", "colspan" | "rowspan") => {
            let n = raw.parse::<u8>().ok()?;
            (2..=64).contains(&n).then(|| Cow::Owned(n.to_string()))
        }
        ("span" | "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6", "style") if raw.len() <= 1024 => {
            let mut css = String::new();
            for entry in raw.split(';') {
                if let Some((name, value)) = entry.split_once(':')
                    && let Some(safe) = property(name.trim(), value.trim())
                {
                    css.push_str(name.trim());
                    css.push(':');
                    css.push_str(&safe);
                    css.push(';');
                }
            }
            (!css.is_empty()).then_some(Cow::Owned(css))
        }
        _ => None,
    }
}
