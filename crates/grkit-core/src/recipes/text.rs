//! Recipes from text that a person copied: the settings of a web page or a
//! post, as the camera's English menus name them, one setting on a line:
//!
//! ```text
//! Kodak Chrome Recipe:
//! Effect: Positive Film
//!      Saturation: +3
//!      ...
//! White Balance: Daylight
//!      WB Compensation: A:10  G:4
//! ISO: up to ISO 6400
//! ```
//!
//! A text can hold more than one recipe, and other words around them. A
//! setting that a recipe gives again starts the next recipe, and so does the
//! next Image Control type. The name of a recipe is the short line before its
//! first setting.

use super::{Exposure, Family, Glow, Grain, Look, NativeLook, Recipe, WhiteBalance, NAME_UNITS};
use crate::native;

/// A recipe that a text gives, before it is made for a camera line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextRecipe {
    /// The name: printable ASCII, at most `NAME_UNITS` characters, or empty
    /// for the automatic name.
    pub name: String,
    /// The Image Control type, as the text names it, normalized (`key`).
    image_type: String,
    /// Each of the nine levels, -4 to +4.
    levels: [Option<i8>; native::LEVEL_COUNT],
    tone: Option<String>,
    grain: Option<u8>,
    grain_size: Option<u8>,
    filter_off: Option<bool>,
    white_balance: Option<usize>,
    /// The A-B shift (A positive) and the G-M shift (M positive).
    shift: Option<(i8, i8)>,
    kelvin: Option<u32>,
    corrections: [Option<String>; 4],
    iso_limit: Option<u32>,
    /// Exposure compensation in thirds of a stop.
    compensation: Option<i8>,
    /// The settings whose values the text gives in a way that this reader
    /// does not take.
    unread: Vec<Unread>,
}

/// A setting of a text recipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextSetting {
    /// A level of `native::PARAMETERS`, by index.
    Level(usize),
    /// The tone parameter of the type (toning, the Cinema tone, ...).
    Tone,
    /// The native grain, or its size.
    Grain,
    /// The filter of a B&W type.
    Filter,
    /// The white balance mode, its shifts, or its color temperature.
    WhiteBalance,
    Shift,
    /// A setting of `native::CORRECTIONS`, by index.
    Correction(usize),
    IsoLimit,
    Compensation,
    /// A setting that this reader knows by name only (HDR intensity).
    Other,
}

/// A setting that the recipe does not take: its value, as the text gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread {
    pub setting: TextSetting,
    pub value: String,
}

/// A recipe made from a text for a camera line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Built {
    pub recipe: Recipe,
    /// The settings that the recipe does not hold: values that the text
    /// gives as a range or in words that this reader does not take, and
    /// values that the camera line does not have.
    pub unread: Vec<Unread>,
    /// The white balance mode of the text, which the line does not have,
    /// and the mode that the recipe holds for it.
    pub replaced_white_balance: Option<(usize, usize)>,
}

/// The camera line has no Image Control type of the text's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotOnCamera;

/// The recipes of a text, in their order.
pub fn parse_text(text: &str) -> Vec<TextRecipe> {
    let mut recipes = Vec::new();
    let mut current = Draft::default();
    // The lines since the last setting: the name of the next recipe is
    // among them.
    let mut words: Vec<&str> = Vec::new();
    for line in text.lines() {
        let line = line
            .trim_start_matches(|c: char| !c.is_alphanumeric())
            .trim();
        if line.is_empty() {
            continue;
        }
        // A line that is a type's name alone sets the type, as a site
        // gives it under the recipe's name ("Cinema (Yellow)").
        let Some((key, value)) =
            setting_line(line).or_else(|| type_known(line).map(|_| (Key::Type, line)))
        else {
            words.push(line);
            continue;
        };
        if key == Key::Name {
            if current.has_settings() {
                recipes.extend(current.finish());
                current = Draft::default();
            }
            current.name = Some(clean_name(value));
            words.clear();
            continue;
        }
        if current.has(key) {
            recipes.extend(current.finish());
            current = Draft::default();
        }
        if !current.has_settings() && current.name.is_none() {
            current.name = words.iter().rev().find_map(|w| name_line(w));
        }
        words.clear();
        current.set(key, value);
    }
    recipes.extend(current.finish());
    recipes
}

impl TextRecipe {
    /// The recipe for camera line `family`, or `NotOnCamera` when the line
    /// has no type of the text's name.
    pub fn build(&self, family: Family) -> Result<Built, NotOnCamera> {
        let native_family = family.native();
        let image_type = type_index(&self.image_type, family).ok_or(NotOnCamera)?;
        let (_, keys) =
            native::TYPES[image_type].families[native_family as usize].ok_or(NotOnCamera)?;
        let mut unread = self.unread.clone();
        let mut skip = |setting: TextSetting, value: String| unread.push(Unread { setting, value });

        let mut levels = [4u8; native::LEVEL_COUNT];
        for (index, level) in self.levels.iter().enumerate() {
            let Some(level) = *level else { continue };
            if keys.contains(&native::PARAMETERS[index].key) {
                levels[index] = (level + 4) as u8;
            } else if level != 0 {
                skip(TextSetting::Level(index), signed(level));
            }
        }

        let tone_key = keys.iter().find(|key| key.starts_with("ColorTone"));
        // A tone that the text does not give, or that this reader cannot
        // read, is the camera's own: some tones have no 0.
        let unset = |key: &str| native::unset_value(native_family, image_type, key);
        let tone = match (&self.tone, tone_key) {
            (None, Some(key)) => unset(key),
            (None, None) => 0,
            (Some(value), Some(key)) => {
                let parameter = native::parameter(key);
                let labels = native::type_parameter_labels(native_family, image_type, parameter);
                match labels.and_then(|labels| tone_value(key, &labels, value)) {
                    Some(stored) => stored,
                    None => {
                        skip(TextSetting::Tone, value.clone());
                        unset(key)
                    }
                }
            }
            (Some(value), None) => {
                if !is_off(value) {
                    skip(TextSetting::Tone, value.clone());
                }
                0
            }
        };

        let filter = match self.filter_off {
            Some(false) => {
                skip(TextSetting::Filter, String::new());
                0
            }
            _ => 0,
        };

        let has_grain = keys.contains(&"Particle");
        let (grain_strength, grain_size) = match self.grain {
            Some(level) if level > 0 && !has_grain => {
                skip(TextSetting::Grain, grain_word(level).into());
                (0, 0)
            }
            Some(level) if level > 0 => {
                let size = if keys.contains(&"ParticleSize") {
                    self.grain_size.unwrap_or(0)
                } else {
                    0
                };
                (level, size)
            }
            _ => (0, 0),
        };

        let mut replaced_white_balance = None;
        let white_balance = if family.monochrome() {
            if self.white_balance.is_some() {
                skip(TextSetting::WhiteBalance, String::new());
            }
            None
        } else {
            self.white_balance.map(|mode| {
                let held = if native::WHITE_BALANCE[mode].labels[native_family as usize].is_some() {
                    mode
                } else {
                    // Multi Auto on GR IV, Auto Warm and Auto White on GR III:
                    // the Auto of the line.
                    replaced_white_balance = Some((mode, 0));
                    0
                };
                let (ba, gm) = self.shift.unwrap_or((0, 0));
                WhiteBalance {
                    mode: held,
                    shift_ba: (ba + 14) as u8,
                    shift_gm: (gm + 14) as u8,
                    kelvin: self.kelvin.unwrap_or(5500),
                }
            })
        };

        let corrections = std::array::from_fn(|index| {
            let value = self.corrections[index].as_ref()?;
            let value = match high_iso_part(value) {
                Some((high_iso, rest)) if index == NOISE_REDUCTION => {
                    // The camera has no Slow Shutter Speed NR in a recipe.
                    skip(TextSetting::Other, rest.to_owned());
                    high_iso
                }
                _ => value.as_str(),
            };
            let stored = label_value(&native::CORRECTIONS[index].labels, value);
            if stored.is_none() {
                skip(TextSetting::Correction(index), value.to_owned());
            }
            stored
        });

        let iso_limit = self.iso_limit.filter(|&limit| {
            let fits = limit <= native_family.iso_max();
            if !fits {
                skip(TextSetting::IsoLimit, limit.to_string());
            }
            fits
        });

        let recipe = Recipe {
            name: self.name.clone(),
            family,
            look: Look::Native(NativeLook {
                image_type,
                levels,
                tone,
                intensity: if keys.contains(&"HdrIntense") {
                    unset("HdrIntense")
                } else {
                    0
                },
                filter,
                grain_strength,
                grain_size,
                solarization: if keys.contains(&"SolarizationType") {
                    unset("SolarizationType")
                } else {
                    0
                },
            }),
            // The whole look: no GRKit Grain or Glow, as a preset.
            grain: Some(Grain { level: 0, size: 0 }),
            grain_style: None,
            grain_tone: None,
            dust: None,
            glow: Some(Glow {
                bloom: 0,
                halation: 0,
                halation_color: (!family.monochrome()).then_some(0),
                halation_size: None,
                softness: None,
            }),
            border: None,
            white_balance,
            corrections,
            exposure: Exposure {
                compensation: self.compensation,
                iso_limit,
                metering: None,
                nd: None,
            },
            enabled: true,
            hidden: false,
            number: 0,
            id: 0,
            later_settings: None,
        };
        Ok(Built {
            recipe,
            unread,
            replaced_white_balance,
        })
    }
}

/// A setting of a line, by the words of its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Key {
    Name,
    Type,
    Level(usize),
    Tone,
    Grain,
    GrainSize,
    Filter,
    WhiteBalance,
    Shift,
    Kelvin,
    Correction(usize),
    IsoLimit,
    Compensation,
    HdrIntensity,
}

/// The names of the settings, as `key` makes them.
const KEYS: &[(&str, Key)] = &[
    ("name", Key::Name),
    ("recipename", Key::Name),
    ("effect", Key::Type),
    ("imagecontrol", Key::Type),
    ("imagecontroltype", Key::Type),
    ("imagecontroleffect", Key::Type),
    ("basedon", Key::Type),
    ("saturation", Key::Level(0)),
    ("hue", Key::Level(1)),
    ("highlowkey", Key::Level(2)),
    ("highlowkeyadjustment", Key::Level(2)),
    ("key", Key::Level(2)),
    ("contrast", Key::Level(3)),
    ("contrasthighlight", Key::Level(4)),
    ("highlightcontrast", Key::Level(4)),
    ("contrasthighlights", Key::Level(4)),
    ("contrastshadow", Key::Level(5)),
    ("shadowcontrast", Key::Level(5)),
    ("contrastshadows", Key::Level(5)),
    ("sharpness", Key::Level(6)),
    ("shading", Key::Level(7)),
    ("vignetting", Key::Level(7)),
    ("clarity", Key::Level(8)),
    ("toning", Key::Tone),
    ("tone", Key::Tone),
    ("colortone", Key::Tone),
    ("grain", Key::Grain),
    ("graineffect", Key::Grain),
    ("grainstrength", Key::Grain),
    ("grainsize", Key::GrainSize),
    ("filtereffect", Key::Filter),
    ("bwfiltereffect", Key::Filter),
    ("filter", Key::Filter),
    ("whitebalance", Key::WhiteBalance),
    ("wb", Key::WhiteBalance),
    ("wbcompensation", Key::Shift),
    ("wbshift", Key::Shift),
    ("wbadjustment", Key::Shift),
    ("wbfinetune", Key::Shift),
    ("whitebalancecompensation", Key::Shift),
    ("whitebalanceshift", Key::Shift),
    ("whitebalanceadjustment", Key::Shift),
    ("colortemperature", Key::Kelvin),
    ("kelvin", Key::Kelvin),
    ("highlightcorrection", Key::Correction(0)),
    ("highlightdr", Key::Correction(0)),
    ("shadowcorrection", Key::Correction(1)),
    ("shadowdr", Key::Correction(1)),
    ("peripheralilluminationcorrection", Key::Correction(2)),
    ("peripheralillumination", Key::Correction(2)),
    ("peripheralillumcorr", Key::Correction(2)),
    ("highisonoisereduction", Key::Correction(3)),
    ("highisonr", Key::Correction(3)),
    ("noisereduction", Key::Correction(3)),
    ("iso", Key::IsoLimit),
    ("isolimit", Key::IsoLimit),
    ("autoiso", Key::IsoLimit),
    ("autoisoupperlimit", Key::IsoLimit),
    ("isoautohighlimit", Key::IsoLimit),
    ("exposurecompensation", Key::Compensation),
    ("exposurecomp", Key::Compensation),
    ("exposure", Key::Compensation),
    ("ev", Key::Compensation),
    ("hdrintensity", Key::HdrIntensity),
    ("intensity", Key::HdrIntensity),
];

/// The names of the types of the color lines and of GR IV Monochrome, by
/// portable index (`native::TYPES`), as `key` makes them.
const COLOR_TYPES: &[(&str, usize)] = &[
    ("standard", 0),
    ("vivid", 1),
    ("monotone", 2),
    ("softmonotone", 3),
    ("hardmonotone", 4),
    ("hicontrastbw", 5),
    ("highcontrastbw", 5),
    ("hicontrastblackwhite", 5),
    ("hicontrastbandw", 5),
    ("negativefilm", 6),
    ("negative", 6),
    ("positivefilm", 7),
    ("positive", 7),
    ("bleachbypass", 8),
    ("retro", 9),
    ("hdrtone", 10),
    ("crossprocessing", 11),
    ("crossprocess", 11),
    ("cinemayellow", 12),
    ("cinemagreen", 13),
];
const MONOCHROME_TYPES: &[(&str, usize)] = &[
    ("standard", 14),
    ("soft", 15),
    ("hicontrast", 16),
    ("highcontrast", 16),
    ("grainy", 17),
    ("solid", 18),
    ("hdrtone", 19),
    ("solarizedeffect", 20),
    ("solarized", 20),
    ("solarization", 20),
];

/// The names of the white balance modes, by portable index
/// (`native::WHITE_BALANCE`). Custom modes hold a measurement of one camera,
/// so a text cannot give them.
const WHITE_BALANCES: &[(&str, usize)] = &[
    ("auto", 0),
    ("awb", 0),
    ("autowb", 0),
    ("autowhitebalance", 0),
    ("multiauto", 1),
    ("multiautowb", 1),
    ("multipatternauto", 1),
    ("multipatternawb", 1),
    ("autowarm", 2),
    ("awbwarmthpriority", 2),
    ("autowhite", 3),
    ("awbwhitepriority", 3),
    ("daylight", 4),
    ("shade", 5),
    ("cloudy", 6),
    ("fluorescentd", 7),
    ("fluorescentdaylight", 7),
    ("fluorescentdaylightcolor", 7),
    ("fluorescentn", 8),
    ("fluorescentdaywhite", 8),
    ("fluorescentdaylightwhite", 8),
    ("fluorescentw", 9),
    ("fluorescentcoolwhite", 9),
    ("fluorescentl", 10),
    ("fluorescentwarmwhite", 10),
    ("tungsten", 11),
    ("incandescent", 11),
    ("cte", 12),
    ("manual", 13),
    ("colortemperature", 14),
    ("kelvin", 14),
];

/// The letters and digits of `text`, in lower case: the form in which the
/// tables give the names.
fn key(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// The setting and the value of a line `Name: value`.
fn setting_line(line: &str) -> Option<(Key, &str)> {
    let (name, value) = line.split_once([':', '：'])?;
    let name = key(name);
    let (_, setting) = KEYS.iter().find(|(words, _)| *words == name)?;
    let value = value.trim();
    // A type line names a known type; other words before a colon are not
    // a recipe ("Effect: classic Kodak slide film aesthetic").
    if *setting == Key::Type && type_known(value).is_none() {
        return None;
    }
    Some((*setting, value))
}

/// The type that `value` names: "Cinema (Yellow)", or "Positive Film (GR
/// III)" with a note.
fn type_known(value: &str) -> Option<String> {
    let known = |value: String| {
        COLOR_TYPES
            .iter()
            .chain(MONOCHROME_TYPES)
            .any(|(name, _)| *name == value)
            .then_some(value)
    };
    known(key(value)).or_else(|| known(key(strip_notes(value))))
}

fn type_index(name: &str, family: Family) -> Option<usize> {
    let table = if family.monochrome() {
        MONOCHROME_TYPES
    } else {
        COLOR_TYPES
    };
    table.iter().find(|(n, _)| *n == name).map(|(_, i)| *i)
}

/// The value without the notes in parentheses after it
/// ("+1/3 (typically)").
fn strip_notes(value: &str) -> &str {
    match value.find('(') {
        Some(at) if at > 0 => value[..at].trim(),
        _ => value.trim(),
    }
}

/// A line that can name the next recipe: a short line, without the word
/// "Recipe" or the camera ("Lanzarote - GR IV") at its end.
fn name_line(line: &str) -> Option<String> {
    let line = line.trim().trim_end_matches([':', '：']).trim();
    let line = line
        .strip_suffix("Recipe")
        .or_else(|| line.strip_suffix("recipe"))
        .unwrap_or(line)
        .trim();
    let line = [" - ", " – ", " — "]
        .iter()
        .find_map(|dash| line.rsplit_once(dash))
        .filter(|(_, camera)| is_camera(camera))
        .map_or(line, |(name, _)| name.trim());
    let name = clean_name(line);
    (!name.is_empty() && line.chars().count() <= 32).then_some(name)
}

/// Whether `words` name a GR camera: "GR IV", "GR IIIx", "GR III HDF".
fn is_camera(words: &str) -> bool {
    let words = words.trim();
    let Some(rest) = words
        .strip_prefix("GR ")
        .or_else(|| words.strip_prefix("gr "))
    else {
        return false;
    };
    let model = rest.split_whitespace().next().unwrap_or("");
    !model.is_empty()
        && model
            .chars()
            .all(|c| matches!(c, 'I' | 'V' | 'x' | 'i' | 'v'))
}

/// `text` as a name that the camera can draw: printable ASCII, at most
/// `NAME_UNITS` characters.
fn clean_name(text: &str) -> String {
    let mut name = String::new();
    for c in text.chars() {
        let c = match c {
            '‘' | '’' | '′' => '\'',
            '“' | '”' => '"',
            '–' | '—' | '−' => '-',
            c if c.is_whitespace() => ' ',
            c => c,
        };
        if (' '..='~').contains(&c) && !(c == ' ' && name.ends_with(' ')) {
            name.push(c);
        }
    }
    let name = name.trim();
    name.chars()
        .take(NAME_UNITS)
        .collect::<String>()
        .trim_end()
        .to_owned()
}

/// The recipe of a text while it is read.
#[derive(Default)]
struct Draft {
    name: Option<String>,
    image_type: Option<String>,
    seen: Vec<Key>,
    recipe: Option<TextRecipe>,
}

impl Draft {
    fn has_settings(&self) -> bool {
        !self.seen.is_empty()
    }

    fn has(&self, key: Key) -> bool {
        self.seen.contains(&key)
    }

    fn recipe(&mut self) -> &mut TextRecipe {
        self.recipe.get_or_insert_with(|| TextRecipe {
            name: String::new(),
            image_type: String::new(),
            levels: [None; native::LEVEL_COUNT],
            tone: None,
            grain: None,
            grain_size: None,
            filter_off: None,
            white_balance: None,
            shift: None,
            kelvin: None,
            corrections: Default::default(),
            iso_limit: None,
            compensation: None,
            unread: Vec::new(),
        })
    }

    fn set(&mut self, key: Key, value: &str) {
        self.seen.push(key);
        let shown = strip_notes(value).to_owned();
        let unread = |recipe: &mut TextRecipe, setting: TextSetting| {
            recipe.unread.push(Unread {
                setting,
                value: shown.clone(),
            })
        };
        match key {
            Key::Name => {}
            Key::Type => self.image_type = type_known(value),
            Key::Level(index) => match level(value) {
                Some(level) => self.recipe().levels[index] = Some(level),
                None => unread(self.recipe(), TextSetting::Level(index)),
            },
            Key::Tone => self.recipe().tone = Some(shown.clone()),
            Key::Grain => match (size_and_intensity(value), grain_level(value)) {
                (Some((size, level)), _) => {
                    let recipe = self.recipe();
                    recipe.grain = Some(level);
                    recipe.grain_size = Some(size);
                }
                (None, Some(level)) => self.recipe().grain = Some(level),
                (None, None) => unread(self.recipe(), TextSetting::Grain),
            },
            Key::GrainSize => match grain_size(value) {
                Some(size) => self.recipe().grain_size = Some(size),
                None => unread(self.recipe(), TextSetting::Grain),
            },
            Key::Filter => self.recipe().filter_off = Some(is_off(value)),
            Key::WhiteBalance => {
                let recipe = self.recipe();
                let mode = white_balance(&mode_words(value)).or_else(|| {
                    white_balance(value.split([',', '(', ';']).next().unwrap_or(value))
                });
                if let Some(kelvin) = kelvin(value) {
                    recipe.kelvin = Some(kelvin);
                }
                match mode.or(recipe.kelvin.map(|_| native::COLOR_TEMPERATURE_MODE)) {
                    Some(mode) => recipe.white_balance = Some(mode),
                    None => unread(recipe, TextSetting::WhiteBalance),
                }
                if let Some(shift) = shift(value) {
                    recipe.shift = Some(shift);
                }
            }
            Key::Shift => match shift(value) {
                Some(shift) => self.recipe().shift = Some(shift),
                None if level(value) == Some(0) || is_off(value) => {}
                None => unread(self.recipe(), TextSetting::Shift),
            },
            Key::Kelvin => match kelvin(value) {
                Some(k) => {
                    let recipe = self.recipe();
                    recipe.kelvin = Some(k);
                    if recipe.white_balance.is_none() {
                        recipe.white_balance = Some(native::COLOR_TEMPERATURE_MODE);
                    }
                }
                None => unread(self.recipe(), TextSetting::WhiteBalance),
            },
            Key::Correction(index) => self.recipe().corrections[index] = Some(shown.clone()),
            Key::IsoLimit => match iso_limit(value) {
                Some(limit) => self.recipe().iso_limit = Some(limit),
                // Auto ISO with no upper limit: the camera's own.
                None if matches!(self::key(value).as_str(), "auto" | "autoiso" | "isoauto") => {}
                None => unread(self.recipe(), TextSetting::IsoLimit),
            },
            Key::Compensation => match compensation(value) {
                Some(thirds) => self.recipe().compensation = Some(thirds),
                None => unread(self.recipe(), TextSetting::Compensation),
            },
            Key::HdrIntensity => unread(self.recipe(), TextSetting::Other),
        }
    }

    /// The recipe, if the text gave its type.
    fn finish(mut self) -> Option<TextRecipe> {
        let image_type = self.image_type.take()?;
        let name = self.name.take().unwrap_or_default();
        let mut recipe = self.recipe().clone();
        recipe.image_type = image_type;
        recipe.name = name;
        Some(recipe)
    }
}

/// A signed whole number: "+3", "-1", "0", "±0".
fn level(value: &str) -> Option<i8> {
    let value = strip_notes(value).replace(['−', '–'], "-").replace('±', "");
    let n: i8 = value.trim().trim_start_matches('+').parse().ok()?;
    (-4..=4).contains(&n).then_some(n)
}

fn signed(n: i8) -> String {
    if n > 0 {
        format!("+{n}")
    } else {
        n.to_string()
    }
}

fn is_off(value: &str) -> bool {
    matches!(
        key(strip_notes(value)).as_str(),
        "off" | "none" | "no" | "0"
    )
}

/// The native grain strength: 0 Off, 1 Low, 2 Mid, 3 High.
/// The grain strength of `value`: 0 Off to 3 High. A number is the one the
/// camera shows, 1 to 3, which is the strength on each camera.
fn grain_level(value: &str) -> Option<u8> {
    // "On (2/3)" does not say which number is the size.
    if strip_notes(value) != value.trim() && value.contains('/') {
        return None;
    }
    match key(strip_notes(value)).as_str() {
        "off" | "none" | "0" => Some(0),
        "low" | "weak" | "on" | "1" => Some(1),
        "mid" | "medium" | "2" => Some(2),
        "high" | "strong" | "3" => Some(3),
        _ => None,
    }
}

/// The grain of "Size 2 / Intensity 1" as the camera shows it, each 1 to 3:
/// the size (stored as the number less 1) and the strength.
fn size_and_intensity(value: &str) -> Option<(u8, u8)> {
    let words: Vec<String> = strip_notes(value)
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    let after = |names: &[&str]| {
        let at = words
            .iter()
            .position(|word| names.contains(&word.as_str()))?;
        words
            .get(at + 1)?
            .parse::<u8>()
            .ok()
            .filter(|n| (1..=3).contains(n))
    };
    Some((after(&["size"])? - 1, after(&["intensity", "strength"])?))
}

fn grain_word(level: u8) -> &'static str {
    match level {
        1 => "Low",
        2 => "Mid",
        _ => "High",
    }
}

/// The native grain size: 0 Small, 1 Medium, 2 Large.
fn grain_size(value: &str) -> Option<u8> {
    match key(strip_notes(value)).as_str() {
        "small" => Some(0),
        "medium" | "mid" => Some(1),
        "large" => Some(2),
        _ => None,
    }
}

/// The words of a white balance line before its first comma, without its
/// shifts and temperature: "Fluorescent (Daylight) B1 M3" gives
/// "Fluorescent (Daylight)".
fn mode_words(value: &str) -> String {
    let value = value.split([',', ';']).next().unwrap_or(value);
    value
        .split_whitespace()
        .filter(|word| shift(word).is_none() && kelvin(word).is_none())
        .collect::<Vec<_>>()
        .join(" ")
}

fn white_balance(value: &str) -> Option<usize> {
    let value = key(value);
    WHITE_BALANCES
        .iter()
        .find(|(name, _)| *name == value)
        .map(|(_, mode)| *mode)
}

/// A color temperature "5200K", in the camera's range and steps.
fn kelvin(value: &str) -> Option<u32> {
    let lower = value.to_ascii_lowercase();
    let k = lower.match_indices('k').find_map(|(at, _)| {
        let before = lower[..at].trim_end();
        // The digits are one byte each; a character before them may not be.
        let digits = before
            .chars()
            .rev()
            .take_while(char::is_ascii_digit)
            .count();
        before[before.len() - digits..].parse::<u32>().ok()
    })?;
    let step = native::TEMPERATURE_STEP;
    let k = (k + step / 2) / step * step;
    (native::TEMPERATURE_MIN..=native::TEMPERATURE_MAX)
        .contains(&k)
        .then_some(k)
}

/// The shifts "A:10 G:4", "B6, M2", "A2": the A-B shift (A positive) and
/// the G-M shift (M positive), each in the camera's range.
fn shift(value: &str) -> Option<(i8, i8)> {
    let chars: Vec<char> = value.chars().collect();
    let (mut ba, mut gm, mut found) = (0i8, 0i8, false);
    let mut i = 0;
    while i < chars.len() {
        let letter = chars[i].to_ascii_uppercase();
        let alone = i == 0 || !chars[i - 1].is_ascii_alphabetic();
        if alone && matches!(letter, 'A' | 'B' | 'G' | 'M') {
            let mut j = i + 1;
            while j < chars.len() && (chars[j] == ':' || chars[j] == ' ') {
                j += 1;
            }
            let sign = match chars.get(j) {
                Some('-' | '−') => {
                    j += 1;
                    -1
                }
                Some('+') => {
                    j += 1;
                    1
                }
                _ => 1,
            };
            let start = j;
            while j < chars.len() && chars[j].is_ascii_digit() {
                j += 1;
            }
            if j > start {
                let n: i8 = chars[start..j].iter().collect::<String>().parse().ok()?;
                let n = sign * n;
                if !(-14..=14).contains(&n) {
                    return None;
                }
                match letter {
                    'A' => ba = n,
                    'B' => ba = -n,
                    'M' => gm = n,
                    _ => gm = -n,
                }
                found = true;
                i = j;
                continue;
            }
        }
        i += 1;
    }
    found.then_some((ba, gm))
}

/// The upper limit of Auto ISO: the largest number of the text ("up to ISO
/// 6400", "ISO 200-3200"), one of `native::ISO_STEPS`.
fn iso_limit(value: &str) -> Option<u32> {
    let value = strip_notes(value).replace(',', "");
    let limit = value
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|n| n.parse::<u32>().ok())
        .max()?;
    native::ISO_STEPS.contains(&limit).then_some(limit)
}

/// One exposure compensation in thirds of a stop: "+1/3", "-2/3", "+1",
/// "+1 1/3", "+0.7", "0". A range ("+1/3 to +1") gives `None`: the camera
/// holds one value.
fn compensation(value: &str) -> Option<i8> {
    let value = strip_notes(value).replace(['−', '–'], "-").replace('±', "");
    let value = value.trim().trim_end_matches("EV").trim();
    if value.contains(" to ") || value.contains('~') || value.matches('-').count() > 1 {
        return None;
    }
    let (sign, rest) = match value.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, value.trim_start_matches('+')),
    };
    let rest = rest.trim();
    let mut thirds = 0i32;
    for part in rest.split_whitespace() {
        if let Some((n, d)) = part.split_once('/') {
            let (n, d): (i32, i32) = (n.parse().ok()?, d.parse().ok()?);
            if d != 3 {
                return None;
            }
            thirds += n;
        } else {
            let stops: f32 = part.parse().ok()?;
            thirds += (stops * 3.0).round() as i32;
        }
    }
    let thirds = sign * thirds;
    let max = native::EXPOSURE_THIRDS_MAX as i32;
    (-max..=max).contains(&thirds).then_some(thirds as i8)
}

/// The stored value of the label of `labels` that `value` names.
fn label_value(labels: &native::Labels, value: &str) -> Option<u8> {
    let value = match key(strip_notes(value)).as_str() {
        "medium" => "mid".to_owned(),
        "weak" => "low".to_owned(),
        "strong" => "high".to_owned(),
        other => other.to_owned(),
    };
    labels
        .values()
        .find(|(label, _)| key(label) == value)
        .map(|(_, stored)| stored as u8)
}

/// The correction index of High-ISO Noise Reduction (`native::CORRECTIONS`).
const NOISE_REDUCTION: usize = 3;

/// The High-ISO part of a line that names the two GR IV Noise Reduction rows
/// ("High-ISO Medium / Slow-SS On"), and the rest of the line.
fn high_iso_part(value: &str) -> Option<(&str, &str)> {
    let (first, rest) = value.split_once('/')?;
    let lower = first.to_ascii_lowercase();
    let at = lower.find("iso")?;
    lower[..at]
        .trim_end_matches(['-', ' '])
        .ends_with("high")
        .then(|| {
            let word = first[at + 3..].trim();
            (word, rest.trim())
        })
}

/// The stored value of the tone `value`: a level ("+2") of a level tone, a
/// label ("Sepia", "Mid"), or the number the camera shows for a Cinema tone.
fn tone_value(key: &str, labels: &native::Labels, value: &str) -> Option<u8> {
    if labels.labels == native::LEVELS.labels {
        let level = level(value)?;
        return Some((level + 4) as u8);
    }
    // The camera shows Bleach Bypass toning as "--", "C", "W" (Normal, Cool,
    // Warm), and "--" is its Off elsewhere.
    if key == "ColorToneBleechBypass" {
        let shown = match self::key(strip_notes(value)).as_str() {
            "" | "off" => "Normal",
            "c" => "Cool",
            "w" => "Warm",
            _ => value,
        };
        return label_value(labels, shown);
    }
    // The camera shows the Cross Processing tone as "B", "M", "Y", with a
    // blue, a magenta and a yellow dot.
    if key == "ColorToneCrossProcess" {
        let shown = match self::key(strip_notes(value)).as_str() {
            "b" | "blue" => "Basic",
            "m" => "Magenta",
            "y" => "Yellow",
            _ => value,
        };
        return label_value(labels, shown);
    }
    // The camera shows a Cinema tone as 1 to 3: its stored value plus 1.
    if key == "ColorToneCinema" {
        if let Ok(shown @ 1..=3) = strip_notes(value).trim_start_matches('+').parse::<u8>() {
            return Some(shown - 1);
        }
    }
    if is_off(value) {
        if let Some(stored) = label_value(labels, "off") {
            return Some(stored);
        }
    }
    label_value(labels, value)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two recipes as a page gives them, with words around them.
    const PAGE: &str = "Street & Travel Recipes
Harbor Slide
Harbor Slide Recipe:
Effect: Positive Film
     Saturation: +2
     Hue: -1
     High/Low Key: -1
     Contrast: +1
     Contrast (Highlight): -2
     Contrast (Shadow): +3
     Sharpness: 0
     Shading: 0
     Clarity: +1
     Highlight Correction: On
     Shadow Correction: Medium
Peripheral Illumination Correction: Off
High-ISO Noise Reduction: Low
White Balance: Daylight
     WB Compensation: A:6  G:2
ISO: up to ISO 3200
Exposure Compensation: +1/3 to +2/3 (typically)
Bright colors for sunny days.
Quiet Mono
Quiet Mono Recipe:
Effect: Hi-Contrast B&W
     High/Low Key: +1
     Grain Effect: Medium
White Balance: Multi Auto
Exposure Compensation: -1/3
";

    #[test]
    fn a_page_gives_each_recipe_with_its_name_and_settings() {
        let recipes = parse_text(PAGE);
        assert_eq!(recipes.len(), 2);
        assert_eq!(recipes[0].name, "Harbor Slide");
        assert_eq!(recipes[1].name, "Quiet Mono");

        let built = recipes[0].build(Family::Gr3).unwrap();
        built.recipe.check().unwrap();
        let Look::Native(look) = &built.recipe.look else {
            panic!("a native look")
        };
        assert_eq!(native::TYPES[look.image_type].label, "PositiveFilm");
        assert_eq!(look.levels, [6, 3, 3, 5, 2, 7, 4, 4, 5]);
        let wb = built.recipe.white_balance.unwrap();
        assert_eq!((wb.mode, wb.shift_ba, wb.shift_gm), (4, 20, 12));
        assert_eq!(
            built.recipe.corrections,
            [Some(1), Some(2), Some(0), Some(1)]
        );
        assert_eq!(built.recipe.exposure.iso_limit, Some(3200));
        assert_eq!(built.recipe.exposure.compensation, None);
        assert_eq!(
            built.unread,
            [Unread {
                setting: TextSetting::Compensation,
                value: "+1/3 to +2/3".into()
            }]
        );
    }

    /// A site's recipe: the type alone on a line under the name, which ends
    /// with the camera.
    #[test]
    fn a_type_alone_on_a_line_sets_the_type() {
        let text = "Lanzarote - GR IV\nCinema (Yellow)\n\nSaturation: 0\nHue: -1\n\
            High/Low Key: +1\nContrast (Highlight): -2\n\
            White Balance: AWB (Warmth Priority) A0 G0\n\nvia a site";
        let recipes = parse_text(text);
        assert_eq!(recipes.len(), 1);
        assert_eq!(recipes[0].name, "Lanzarote");
        let built = recipes[0].build(Family::Gr4).unwrap();
        let Look::Native(look) = &built.recipe.look else {
            panic!("a native look")
        };
        assert_eq!(native::TYPES[look.image_type].label, "CinemaYellow");
        assert_eq!(look.levels[..5], [4, 3, 5, 4, 2]);
    }

    #[test]
    fn numbers_are_read_as_the_camera_shows_them() {
        let look = |text: &str, family| {
            let built = parse_text(text)[0].build(family).unwrap();
            assert!(built.unread.is_empty(), "{:?}", built.unread);
            let Look::Native(look) = built.recipe.look else {
                panic!("a native look")
            };
            look
        };
        let cinema = look(
            "Cinema (Yellow)\nToning: 3\nGrain: Size 1 / Intensity 2",
            Family::Gr4,
        );
        assert_eq!(
            (cinema.tone, cinema.grain_strength, cinema.grain_size),
            (2, 2, 0)
        );
        assert_eq!(look("Monotone\nGrain: 3", Family::Gr3).grain_strength, 3);

        assert_eq!(look("Cross Processing\nToning: Y", Family::Gr3).tone, 2);
        assert_eq!(look("Bleach Bypass\nToning: Off", Family::Gr3).tone, 1);
        assert_eq!(look("Bleach Bypass\nToning: W", Family::Gr3).tone, 3);
        // Without a toning line the tone is the camera's: Bleach Bypass has
        // no 0, and a recipe with it does not go on the camera.
        let bleach = parse_text("Bleach Bypass\nSaturation: -2")[0]
            .build(Family::Gr4)
            .unwrap();
        let Look::Native(ref native) = bleach.recipe.look else {
            panic!("a native look")
        };
        assert_eq!(native.tone, 1);
        assert!(bleach.recipe.check().is_ok());

        let nr = parse_text("Standard\nNoise Reduction: High-ISO Medium / Slow-SS On")[0]
            .build(Family::Gr4)
            .unwrap();
        assert_eq!(nr.recipe.corrections[3], Some(2));
        assert_eq!(nr.unread.len(), 1);

        let unclear = parse_text("Positive Film\nGrain: On (2/3)")[0]
            .build(Family::Gr4)
            .unwrap();
        assert_eq!(unclear.unread.len(), 1);
    }

    #[test]
    fn short_setting_names_are_read() {
        let text = "Night Walk - GR III\nRetro\n\nSaturation: +1\n\
            White Balance: Fluorescent (Daylight) B1 M3\nHighlight DR: On\n\
            Shadow DR: Medium\nPeripheral Illum. Corr.: Off\nISO: Auto ISO\n\
            Exposure comp: +0.3\n\nvia a site";
        let built = parse_text(text)[0].build(Family::Gr3).unwrap();
        assert!(built.unread.is_empty(), "{:?}", built.unread);
        let wb = built.recipe.white_balance.unwrap();
        assert_eq!((wb.mode, wb.shift_ba, wb.shift_gm), (7, 13, 17));
        assert_eq!(built.recipe.corrections[..3], [Some(1), Some(2), Some(0)]);
        assert_eq!(built.recipe.exposure.compensation, Some(1));

        for (line, family, mode) in [
            ("AWB (White Priority) A5 G1", Family::Gr4, 3),
            ("Multi-Auto WB B5 G0", Family::Gr3, 1),
            ("Fluorescent (Daylight White) A14 G8", Family::Gr3, 8),
        ] {
            let text = format!("Standard\nWhite Balance: {line}");
            let built = parse_text(&text)[0].build(family).unwrap();
            assert_eq!(built.recipe.white_balance.unwrap().mode, mode, "{line}");
        }
    }

    #[test]
    fn a_line_takes_the_nearest_values_or_none() {
        let mono = &parse_text(PAGE)[1];
        let built = mono.build(Family::Gr4).unwrap();
        built.recipe.check().unwrap();
        assert_eq!(built.replaced_white_balance, Some((1, 0)));
        assert_eq!(built.recipe.exposure.compensation, Some(-1));
        let Look::Native(look) = &built.recipe.look else {
            panic!("a native look")
        };
        assert_eq!(look.grain_strength, 2);

        let cinema = parse_text("Effect: Cinema (Yellow)\nSaturation: +1");
        assert_eq!(cinema.len(), 1);
        assert_eq!(cinema[0].build(Family::Gr3), Err(NotOnCamera));
        assert!(cinema[0].build(Family::Gr4).is_ok());
    }

    #[test]
    fn a_kelvin_after_other_script_reads() {
        let text = parse_text("Effect: Positive Film\nWhite Balance: 约5200K, A:2");
        let wb = text[0].build(Family::Gr3).unwrap().recipe.white_balance;
        assert_eq!(wb.map(|wb| (wb.kelvin, wb.shift_ba)), Some((5200, 16)));
    }

    #[test]
    fn words_without_a_type_give_no_recipe() {
        assert!(parse_text("Effect: a warm look\nSaturation: +2").is_empty());
        assert!(parse_text("https://example.com/recipes").is_empty());
    }
}
