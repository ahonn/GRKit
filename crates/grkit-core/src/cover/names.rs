//! The default cover of a Look, from its name or the name of its file, as the site makes it
//! (`coverFromFile` of `web/src/import/names.ts`). Both follow the cases of
//! `web/src/import/coverNames.json`.

use super::{looks::BRANDS, Cover, Film, Layout, TEXT_MAX};

/// The film box texts of a name: brand, film name, and number (empty for none).
pub(super) fn fields(name: &str) -> (String, String, String) {
    let owned_words: Vec<String> = name
        .split(|c: char| !('\x21'..='\x7e').contains(&c) || c == '_')
        .filter(|word| !word.is_empty() && !technical(word))
        .flat_map(|word| {
            // A known brand inside a hyphenated word starts its own word, and the parts
            // before it (a publisher) are left out.
            let parts: Vec<&str> = word.split('-').collect();
            match parts.iter().position(|part| brand(part).is_some()) {
                None => vec![word.to_owned()],
                Some(at) => {
                    let mut words = vec![parts[at].to_owned()];
                    if parts.len() > at + 1 {
                        words.push(parts[at + 1..].join("-"));
                    }
                    words
                }
            }
        })
        .collect();
    let words: Vec<&str> = owned_words.iter().map(String::as_str).collect();
    let digits = |word: &str| word.bytes().take_while(u8::is_ascii_digit).count();
    let speed = |word: &str, least: usize| {
        let n = digits(word);
        n >= least && word.len() - n <= 1 && word.bytes().skip(n).all(|b| b.is_ascii_alphabetic())
    };
    let number = words
        .iter()
        .find(|word| speed(word, 2))
        .or_else(|| words.iter().find(|word| speed(word, 1)))
        .or_else(|| {
            words
                .iter()
                .find(|word| word.bytes().any(|b| b.is_ascii_digit()))
        })
        .copied();
    let known = words.iter().find_map(|word| brand(word));
    let rest: Vec<&str> = words
        .iter()
        .copied()
        .filter(|word| Some(*word) != number && digits(word) != word.len() && brand(word).is_none())
        .collect();
    let first = rest.first().copied().unwrap_or("");
    let others = rest.get(1..).unwrap_or_default();
    let split: Vec<&str> = first.split('-').filter(|part| !part.is_empty()).collect();
    let head = split.first().copied().unwrap_or("");
    let tail = split.get(1..).unwrap_or_default();
    // An unknown brand is the first other word in capitals, up to a hyphen only when the part
    // before it is in lowercase (a publisher prefix): "wunjo-TEAL_ORANGE" gives WUNJO and
    // TEAL ORANGE. Without a brand, CUSTOM and the words as the film name.
    let prefix = !tail.is_empty() && head == head.to_ascii_lowercase();
    let (brand_text, film): (String, Vec<String>) = if let Some(known) = known {
        (known.to_owned(), owned(&rest))
    } else if prefix {
        let mut film = vec![tail.join("-")];
        film.extend(owned(others));
        (head.to_ascii_uppercase(), film)
    } else if rest.len() >= 2 && tail.is_empty() {
        (head.to_ascii_uppercase(), owned(others))
    } else {
        ("CUSTOM".to_owned(), owned(&rest))
    };
    let name = cut(&fit_words(&film, TEXT_MAX, " ").to_ascii_uppercase());
    let brand_text = cut(&brand_text);
    (
        if brand_text.is_empty() {
            "CUSTOM".into()
        } else {
            brand_text
        },
        if name.is_empty() { "LOOK".into() } else { name },
        cut(&number.unwrap_or("").to_ascii_uppercase()),
    )
}

impl Cover {
    /// The default cover of a Look named `name`: a gray film box. A known film brand of the
    /// name is the brand, else its first other word in capitals, else CUSTOM; its first film
    /// speed, such as 400 or 200T, is the number. A number that the box cannot draw is left
    /// out, as the site leaves it out.
    pub fn for_name(name: &str) -> Cover {
        let (brand, name, number) = fields(name);
        let film = |name: String, number: String| {
            Cover::Film(Film {
                layout: Layout::Box,
                brand: brand.clone(),
                name,
                number: (!number.is_empty()).then_some(number),
                colors: None,
            })
        };
        let full = film(name.clone(), number.clone());
        if number.is_empty() || full.fits() {
            return full;
        }
        // Without a film name, the number can take its place.
        if name == "LOOK" {
            let number_as_name = film(number, String::new());
            if number_as_name.fits() {
                return number_as_name;
            }
        }
        film(name, String::new())
    }

    /// The default cover of a Look made from the file `file`: the cover of its name without
    /// the extension (`for_name`).
    pub fn for_file(file: &str) -> Cover {
        Cover::for_name(file.rsplit_once('.').map_or(file, |(stem, _)| stem))
    }
}

/// True for a word of a LUT file name that names an encoding, a gamut, or a format, not the
/// look (`TECHNICAL`).
pub fn technical(word: &str) -> bool {
    let w = word.to_ascii_lowercase();
    let opt = |t: &str, s: &str| t.strip_prefix(s).unwrap_or(t).to_owned();
    let opt_digit = |t: &str| {
        let mut chars = t.chars();
        match chars.next() {
            Some(c) if c.is_ascii_digit() => chars.as_str().to_owned(),
            _ => t.to_owned(),
        }
    };
    // `<lead>-?log`, then the rest after it.
    let log = |lead: &str| -> Option<String> {
        let t = w.strip_prefix(lead)?;
        opt(t, "-").strip_prefix("log").map(str::to_owned)
    };
    let gamut = |lead: &str| w.strip_prefix(lead).is_some_and(|t| opt(t, "-") == "gamut");
    let digits_then = |t: &str, rest: &str| {
        let n = t.bytes().take_while(u8::is_ascii_digit).count();
        n > 0 && &t[n..] == rest
    };
    let version = || {
        let Some(t) = w.strip_prefix('v') else {
            return false;
        };
        let t = opt(t, ".");
        let mut groups = t.split('.');
        groups.all(|g| !g.is_empty() && g.bytes().all(|b| b.is_ascii_digit()))
    };
    log("f").is_some_and(|t| opt(&opt(&t, "2"), "c").is_empty())
        || log("v").is_some_and(|t| t.is_empty())
        || ["s", "l", "n", "d", "c"]
            .iter()
            .any(|lead| log(lead).is_some_and(|t| opt_digit(&t).is_empty()))
        || w.strip_prefix("logc")
            .is_some_and(|t| opt_digit(t).is_empty())
        || gamut("f")
        || gamut("v")
        || w.strip_prefix("bt").is_some_and(|t| opt(t, ".") == "709")
        || w.strip_prefix("rec").is_some_and(|t| opt(t, ".") == "709")
        || digits_then(&w, "grid")
        || version()
        || matches!(
            w.as_str(),
            "log"
                | "to"
                | "709"
                | "srgb"
                | "displayp3"
                | "p3"
                | "d50"
                | "d55"
                | "d60"
                | "d65"
                | "lut"
                | "luts"
                | "cube"
        )
}

/// The catalog spelling of the film brand `word`, when it is one.
fn brand(word: &str) -> Option<&'static str> {
    BRANDS
        .iter()
        .find(|(key, _)| word.eq_ignore_ascii_case(key))
        .map(|(_, brand)| *brand)
}

fn owned(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

/// The first `TEXT_MAX` characters, trimmed.
fn cut(text: &str) -> String {
    text.chars()
        .take(TEXT_MAX)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// The leading whole words that fit in `limit` characters. A first word that is too long
/// keeps its leading parts split at hyphens (joined by `separator`), or else its first
/// `limit` characters (`fitWords`).
fn fit_words(words: &[String], limit: usize, separator: &str) -> String {
    let mut words = words.iter().filter(|word| !word.is_empty());
    let first = words.next().map_or("", String::as_str);
    if first.len() > limit {
        let mut parts = first.split('-').filter(|part| !part.is_empty());
        let mut text = parts.next().unwrap_or("").to_owned();
        for part in parts {
            if text.len() + separator.len() + part.len() > limit {
                break;
            }
            text = format!("{text}{separator}{part}");
        }
        return cut(&text);
    }
    let mut text = first.to_owned();
    for word in words {
        if text.len() + 1 + word.len() > limit {
            break;
        }
        text = format!("{text} {word}");
    }
    text.trim().to_owned()
}
