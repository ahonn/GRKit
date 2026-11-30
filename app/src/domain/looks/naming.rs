//! The name and the ID of a Look imported on the phone.

use std::collections::BTreeSet;

use super::{ID_MAX, IMPORT_PREFIX, NAME_MAX};

/// A Look name the camera accepts: 1 to 16 printable ASCII characters
/// without spaces at either end.
pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= NAME_MAX
        && name == name.trim()
        && name.bytes().all(|b| (0x20..=0x7e).contains(&b))
}

/// Words of LUT file names that name an encoding or a format, not the look.
fn technical(word: &str) -> bool {
    let w = word.to_ascii_lowercase();
    let w = w.trim_matches(|c: char| !c.is_ascii_alphanumeric());
    matches!(
        w,
        "flog"
            | "f-log"
            | "flog2"
            | "f-log2"
            | "flog2c"
            | "vlog"
            | "v-log"
            | "slog"
            | "slog2"
            | "slog3"
            | "s-log3"
            | "logc"
            | "logc3"
            | "logc4"
            | "log"
            | "to"
            | "bt709"
            | "bt.709"
            | "rec709"
            | "rec.709"
            | "709"
            | "srgb"
            | "p3"
            | "displayp3"
            | "d65"
            | "lut"
            | "luts"
            | "cube"
            | "xmp"
    ) || (w.ends_with("grid") && w[..w.len() - 4].bytes().all(|b| b.is_ascii_digit()))
}

/// A Look name from a file name: the stem without technical words, cut to the
/// whole words that fit 16 characters.
pub fn name_from_file(file: &str) -> String {
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    let words: Vec<String> = stem
        .split(|c: char| c == '_' || c.is_whitespace() || !(c.is_ascii_graphic()))
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect();
    let kept: Vec<&String> = words.iter().filter(|w| !technical(w)).collect();
    let chosen: Vec<&String> = if kept.is_empty() {
        words.iter().collect()
    } else {
        kept
    };
    let mut text = String::new();
    for word in chosen {
        let next = if text.is_empty() {
            word.clone()
        } else {
            format!("{text} {word}")
        };
        if next.len() > NAME_MAX {
            if text.is_empty() {
                text = word.chars().take(NAME_MAX).collect();
            }
            break;
        }
        text = next;
    }
    let text = text.trim().to_owned();
    if valid_name(&text) {
        text
    } else {
        "Imported Look".into()
    }
}

/// A new Look ID for `name`: `lut-` and the lowercase letters and digits of
/// the name, with a number when the ID is taken. The ID also needs a code of
/// its own (`grkit_core::recipes::effect_code`), apart from the codes of
/// `taken` and of the unlockable looks, and out of the native page of GR IV:
/// recipes name a Look by its code, and the camera service refuses such an ID.
pub fn import_id(name: &str, taken: &BTreeSet<String>) -> String {
    let mut slug = String::new();
    for c in name.to_ascii_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c);
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug = slug.trim_matches('-');
    let slug = if slug.is_empty() { "look" } else { slug };
    let mut base: String = format!("{IMPORT_PREFIX}{slug}")
        .chars()
        .take(ID_MAX - 3)
        .collect();
    while base.ends_with('-') {
        base.pop();
    }
    let code = grkit_core::recipes::effect_code;
    let unlockable = grkit_core::gr4_looks::LOOKS
        .iter()
        .map(|look| look.effect_id)
        .chain(grkit_core::gr2_looks::TARGETS.iter().map(|(id, _)| *id));
    let codes: BTreeSet<u16> = taken
        .iter()
        .map(String::as_str)
        .chain(unlockable)
        .map(code)
        .collect();
    let free =
        |id: &str| !taken.contains(id) && !codes.contains(&code(id)) && code(id) >> 8 != 0x01;
    let mut id = base.clone();
    let mut number = 2;
    while !free(&id) {
        id = format!("{base}-{number}");
        number += 1;
    }
    id
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_follow_the_camera_rule() {
        assert!(valid_name("Portra 400"));
        assert!(!valid_name(""));
        assert!(!valid_name(" Portra"));
        assert!(!valid_name("A name that is too long"));
        assert!(!valid_name("Fuji\u{e9}"));
        assert_eq!(
            name_from_file("Kodak_Portra_400_F-Log2_to_Rec709.cube"),
            "Kodak Portra 400"
        );
        assert_eq!(name_from_file("cube.cube"), "cube");
        assert_eq!(
            name_from_file("Superlongfilenamewithoutspaces.cube"),
            "Superlongfilenam"
        );
    }

    #[test]
    fn import_ids_are_unique_and_valid() {
        let mut taken = BTreeSet::new();
        let id = import_id("Kodak Portra 400", &taken);
        assert_eq!(id, "lut-kodak-portra-400");
        taken.insert(id);
        assert_eq!(
            import_id("Kodak Portra 400", &taken),
            "lut-kodak-portra-400-2"
        );
        // lut-test-146 and lut-test-1220 have the code 0x0a41, and
        // lut-page-38 is in the native page of GR IV (0x01ca).
        let taken = BTreeSet::from(["lut-test-146".to_owned()]);
        assert_eq!(import_id("Test 1220", &taken), "lut-test-1220-2");
        assert_eq!(import_id("Page 38", &BTreeSet::new()), "lut-page-38-2");
        let long = import_id("A very long name for a look indeed", &BTreeSet::new());
        assert!(long.len() <= ID_MAX - 3);
        assert!(grkit_core::effects::valid_id(&long));
    }
}
