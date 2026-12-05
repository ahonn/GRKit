//! The payload of a share link: the text after `#` of `grkit.app/recipe#…`
//! and `grkit.app/filmlook#…`, base64url without padding (`to_text`).
//!
//! A recipe travels as its words, its camera line, and its name. A GRKit
//! Look of the recipe travels as its ID: the receiver gets a built-in Look
//! from the catalog and unlocks a firmware Look from its own firmware. Only an
//! imported Look (`IMPORTED_PREFIX`) also travels as data, and a Film Look
//! link holds such data alone.
//!
//! The data of a Look is its GRF without the icon, which the cover draws
//! again, and with the curves as second differences, compressed with raw
//! deflate. The receiver builds the same GRF, byte for byte.
//!
//! Layout, version 1:
//! - byte 0: the version; byte 1: the kind (`KIND_RECIPE`, `KIND_LOOK`).
//! - A recipe: the camera line (`Family::code`), the six words of 29 bits
//!   packed little-endian (22 bytes), the length of the name and its ASCII.
//! - Then tagged fields: a tag byte, a varint length, the value. A decoder
//!   skips a tag it does not know.
use std::fmt;
use std::io::{Read, Write};

use anyhow::{bail, ensure, Context, Result};
use flate2::{read::DeflateDecoder, write::DeflateEncoder, Compression};

use crate::abi::{GRF_CRC, GRF_CURVES, GRF_ICON, RECIPE_NAME_CHARS, RECIPE_WORDS};
use crate::cover::Cover;
use crate::effects;
use crate::recipes::{effect_code, Family, Look, Recipe, WORD_LIMIT};

/// The version that this encoder writes and the newest that it reads.
pub const VERSION: u8 = 1;
pub const KIND_RECIPE: u8 = 1;
pub const KIND_LOOK: u8 = 2;
/// The ID of the GRKit Look of a recipe (ASCII).
const TAG_LOOK_ID: u8 = 1;
/// The data of an imported Look (`encode_look_data`).
const TAG_LOOK_DATA: u8 = 2;
/// The prefix of the ID of an imported Look: only such a Look travels as data.
pub const IMPORTED_PREFIX: &str = "lut-";
/// The most bytes of a payload.
pub const PAYLOAD_MAX: usize = 4096;
/// The most bytes of the data of a Look after decompression.
pub const LOOK_DATA_MAX: usize = 16 * 1024;

const WORD_BITS: usize = 29;
const PACKED_WORDS: usize = (RECIPE_WORDS * WORD_BITS).div_ceil(8);
const _: () = assert!(WORD_LIMIT == 1 << WORD_BITS);
/// The end of the icon: the extension of the GRF starts here.
const ICON_END: usize = GRF_ICON + effects::ICON_SIZE;

/// An imported Look: its GRF, and the cover that draws its icon.
#[derive(Clone, Debug, PartialEq)]
pub struct SharedLook {
    pub grf: Vec<u8>,
    pub cover: Cover,
}

impl SharedLook {
    /// The ID of the effect of the GRF.
    pub fn id(&self) -> Result<String> {
        Ok(effects::Header::read(&self.grf)?.id)
    }
}

/// What a payload holds.
#[derive(Clone, Debug, PartialEq)]
pub enum Shared {
    /// A recipe, with the ID of its GRKit Look and the data of that Look
    /// when it is imported.
    Recipe {
        recipe: Recipe,
        look_id: Option<String>,
        look: Option<SharedLook>,
    },
    /// A Film Look alone.
    Look(SharedLook),
}

/// The payload has a newer version than this decoder: the app or the site
/// needs an update.
#[derive(Debug, PartialEq, Eq)]
pub struct NewerVersion(pub u8);

impl fmt::Display for NewerVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "The link has version {}; this GRKit reads up to {VERSION}",
            self.0
        )
    }
}

impl std::error::Error for NewerVersion {}

/// The payload of `recipe`. `look_id` names its GRKit Look; `look` is the
/// data of that Look when it is imported. The recipe goes without its place:
/// a receiver has it on and shown.
pub fn encode_recipe(
    recipe: &Recipe,
    look_id: Option<&str>,
    look: Option<&SharedLook>,
) -> Result<Vec<u8>> {
    let mut recipe = recipe.clone();
    recipe.enabled = true;
    recipe.hidden = false;
    let words = recipe.words()?;
    check_look(&recipe, look_id, look)?;
    let mut out = vec![VERSION, KIND_RECIPE, recipe.family.code()];
    out.extend(pack(&words));
    out.push(recipe.name.len() as u8);
    out.extend(recipe.name.as_bytes());
    if let Some(id) = look_id {
        put_tag(&mut out, TAG_LOOK_ID, id.as_bytes());
    }
    if let Some(look) = look {
        put_tag(&mut out, TAG_LOOK_DATA, &encode_look_data(look)?);
    }
    ensure!(out.len() <= PAYLOAD_MAX, "The share link is too long");
    Ok(out)
}

/// The payload of an imported Film Look alone.
pub fn encode_look(look: &SharedLook) -> Result<Vec<u8>> {
    let mut out = vec![VERSION, KIND_LOOK];
    put_tag(&mut out, TAG_LOOK_DATA, &encode_look_data(look)?);
    ensure!(out.len() <= PAYLOAD_MAX, "The share link is too long");
    Ok(out)
}

/// What `payload` holds, after each check. A newer version is the error
/// `NewerVersion`.
pub fn decode(payload: &[u8]) -> Result<Shared> {
    ensure!(payload.len() <= PAYLOAD_MAX, "The share link is too long");
    let mut at = Reader::new(payload);
    let version = at.byte()?;
    if version > VERSION {
        return Err(NewerVersion(version).into());
    }
    ensure!(version >= 1, "The share link has no version");
    let kind = at.byte()?;
    let recipe = match kind {
        KIND_RECIPE => {
            let family = family_of(at.byte()?)?;
            let words = unpack(at.take(PACKED_WORDS)?);
            let length = usize::from(at.byte()?);
            ensure!(length <= RECIPE_NAME_CHARS, "The recipe name is too long");
            let name = std::str::from_utf8(at.take(length)?)
                .ok()
                .filter(|name| name.bytes().all(|b| (0x20..=0x7e).contains(&b)))
                .context("The recipe name is not printable ASCII")?
                .to_owned();
            let recipe = Recipe::from_words(name, family, words)?;
            recipe.words()?;
            Some(recipe)
        }
        KIND_LOOK => None,
        _ => bail!("Unknown share link kind {kind}"),
    };
    let (mut look_id, mut look) = (None, None);
    while !at.done() {
        let tag = at.byte()?;
        let length = at.varint()? as usize;
        let value = at.take(length)?;
        match tag {
            TAG_LOOK_ID => {
                ensure!(look_id.is_none(), "The share link names two Looks");
                let id = std::str::from_utf8(value)
                    .ok()
                    .filter(|id| effects::valid_id(id))
                    .context("The Look ID of the share link is invalid")?;
                look_id = Some(id.to_owned());
            }
            TAG_LOOK_DATA => {
                ensure!(look.is_none(), "The share link holds two Looks");
                look = Some(decode_look_data(value)?);
            }
            _ => {}
        }
    }
    match recipe {
        Some(recipe) => {
            check_look(&recipe, look_id.as_deref(), look.as_ref())?;
            Ok(Shared::Recipe {
                recipe,
                look_id,
                look,
            })
        }
        None => {
            ensure!(look_id.is_none(), "A Film Look link names no other Look");
            Ok(Shared::Look(
                look.context("The Film Look link holds no Look")?,
            ))
        }
    }
}

/// The Look of a recipe: an ID for a GRKit Look, whose code the words hold;
/// data only for an imported Look, with the same ID; nothing else for
/// another look.
fn check_look(recipe: &Recipe, look_id: Option<&str>, look: Option<&SharedLook>) -> Result<()> {
    let Look::Effect { code, .. } = recipe.look else {
        ensure!(
            look_id.is_none() && look.is_none(),
            "The recipe has no GRKit Look"
        );
        return Ok(());
    };
    let id = look_id.context("The share link does not name the Look of the recipe")?;
    ensure!(
        effect_code(id) == code,
        "The Look ID does not match the code of the recipe"
    );
    if let Some(look) = look {
        ensure!(look.id()? == id, "The Look data has another ID");
    }
    Ok(())
}

/// The data of an imported Look (module docs), compressed.
pub fn encode_look_data(look: &SharedLook) -> Result<Vec<u8>> {
    let grf = &look.grf;
    let (effect, icon) = effects::decode(grf)?;
    ensure!(
        effect.id.starts_with(IMPORTED_PREFIX) && effect.native_look.is_none(),
        "Only an imported Look travels as data"
    );
    ensure!(
        look.cover.matches(&icon),
        "The cover does not draw the icon of the Look"
    );
    let mut raw = vec![size_class(grf.len())?];
    let mut header = grf[..GRF_CURVES].to_vec();
    header[GRF_CRC..GRF_CRC + 4].fill(0);
    raw.extend(header);
    let cover = serde_json::to_vec(&look.cover.to_json())?;
    put_varint(&mut raw, cover.len() as u32);
    raw.extend(cover);
    for channel in 0..3 {
        let curve: Vec<i32> = (0..256)
            .map(|i| {
                i32::from(u16::from_le_bytes(read2(
                    grf,
                    GRF_CURVES + 2 * (channel * 256 + i),
                )))
            })
            .collect();
        let mut previous = (0, 0);
        for value in curve {
            let step = value - previous.0;
            put_varint(&mut raw, zigzag(step - previous.1));
            previous = (value, step);
        }
    }
    raw.extend(&grf[ICON_END..]);
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(&raw)?;
    Ok(encoder.finish()?)
}

/// The Look of `encode_look_data`: the same GRF, and its cover.
pub fn decode_look_data(data: &[u8]) -> Result<SharedLook> {
    let mut raw = Vec::new();
    DeflateDecoder::new(data)
        .take(LOOK_DATA_MAX as u64 + 1)
        .read_to_end(&mut raw)
        .context("The Look data is not valid")?;
    ensure!(raw.len() <= LOOK_DATA_MAX, "The Look data is too large");
    let mut at = Reader::new(&raw);
    let size = match at.byte()? {
        0 => effects::SIZE,
        1 => effects::SIZE_WITH_LEVELS,
        class => bail!("Unknown Look size {class}"),
    };
    let mut grf = vec![0; size];
    grf[..GRF_CURVES].copy_from_slice(at.take(GRF_CURVES)?);
    let length = at.varint()? as usize;
    let cover = serde_json::from_slice(at.take(length)?).context("The cover is not valid")?;
    let cover = Cover::from_json(&cover)?;
    for channel in 0..3 {
        let mut previous = (0i32, 0i32);
        for i in 0..256 {
            let step = previous.1 + unzigzag(at.varint()?);
            let value = previous.0 + step;
            ensure!(
                (0..=i32::from(u16::MAX)).contains(&value),
                "The Look curve is out of range"
            );
            let place = GRF_CURVES + 2 * (channel * 256 + i);
            grf[place..place + 2].copy_from_slice(&(value as u16).to_le_bytes());
            previous = (value, step);
        }
    }
    ensure!(
        at.rest().len() == size - ICON_END,
        "The Look data has the wrong length"
    );
    grf[ICON_END..].copy_from_slice(at.rest());
    grf[GRF_ICON..ICON_END].copy_from_slice(&cover.pixels()?);
    let crc = effects::checksum(&grf);
    grf[GRF_CRC..GRF_CRC + 4].copy_from_slice(&crc.to_le_bytes());
    let (effect, _) = effects::decode(&grf)?;
    ensure!(
        effect.id.starts_with(IMPORTED_PREFIX) && effect.native_look.is_none(),
        "Only an imported Look travels as data"
    );
    Ok(SharedLook { grf, cover })
}

/// The shared Look under the ID `id`, and the recipe that uses it with the
/// code of that ID: the receiver gives a shared Look another ID when it
/// already has a Look with its ID and other content (`next_import_id`).
pub fn with_id(look: &SharedLook, recipe: Option<&mut Recipe>, id: &str) -> Result<SharedLook> {
    ensure!(
        id.starts_with(IMPORTED_PREFIX) && effects::valid_id(id),
        "Invalid Look ID {id}"
    );
    let header = effects::Header::read(&look.grf)?;
    let grf = effects::relabel(&look.grf, id, &header.name, &header.icon)?;
    if let Some(recipe) = recipe {
        if let Look::Effect { code, .. } = &mut recipe.look {
            *code = effect_code(id);
        }
    }
    Ok(SharedLook {
        grf,
        cover: look.cover.clone(),
    })
}

/// The content key of a Look file: the SHA-256 of the file with its ID, its
/// name, and its icon cleared. A rename, a new cover, or another ID keep the
/// key, so the same Look under two names is found once.
pub fn look_content_key(grf: &[u8]) -> Result<String> {
    let (mut effect, _) = effects::decode(grf)?;
    effect.id = format!("{IMPORTED_PREFIX}key");
    // A file needs a name: one fixed name for all.
    effect.name = "Key".into();
    let blank = vec![0; effects::ICON_SIZE];
    Ok(crate::packaging::sha256(&effect.encode(&blank)?))
}

/// The content key of a recipe: its words without the name, the place, and
/// the number, with the content key of its imported Look (`look_key`) in
/// place of that Look's code, so a recipe whose Look moved to another ID is
/// the same. `look_key` is `None` for a recipe on a built-in Look or none.
pub fn recipe_content_key(recipe: &Recipe, look_key: Option<&str>) -> Result<String> {
    let mut recipe = recipe.clone();
    recipe.name.clear();
    recipe.enabled = true;
    recipe.hidden = false;
    recipe.number = 0;
    // An imported Look is named by its content key: its code follows its ID,
    // so one fixed code stands for all. A built-in Look keeps its code.
    if let (Some(_), Look::Effect { code, .. }) = (look_key, &mut recipe.look) {
        *code = effect_code(&format!("{IMPORTED_PREFIX}key"));
    }
    let mut bytes: Vec<u8> = recipe
        .words()?
        .iter()
        .flat_map(|word| word.to_le_bytes())
        .collect();
    bytes.push(recipe.family.code());
    bytes.extend_from_slice(look_key.unwrap_or_default().as_bytes());
    Ok(crate::packaging::sha256(&bytes))
}

/// The first ID `<id>-2`, `<id>-3`, … that `taken` refuses neither as an ID
/// nor by its code (`effect_code`).
pub fn next_import_id(id: &str, taken: impl Fn(&str, u16) -> bool) -> Result<String> {
    for n in 2..1000 {
        let suffix = format!("-{n}");
        let base: String = id.chars().take(effects::ID_MAX - suffix.len()).collect();
        let candidate = format!("{}{suffix}", base.trim_end_matches('-'));
        if effects::valid_id(&candidate) && !taken(&candidate, effect_code(&candidate)) {
            return Ok(candidate);
        }
    }
    bail!("No free Look ID for {id}")
}

const BASE64URL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// `payload` as base64url without padding, the text after `#` of a link.
pub fn to_text(payload: &[u8]) -> String {
    let mut out = String::with_capacity(payload.len().div_ceil(3) * 4);
    for chunk in payload.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
        for i in 0..=chunk.len() {
            out.push(BASE64URL[(n >> (18 - 6 * i) & 63) as usize] as char);
        }
    }
    out
}

/// The payload of `text`: base64url without padding.
pub fn from_text(text: &str) -> Result<Vec<u8>> {
    ensure!(
        text.len() <= PAYLOAD_MAX.div_ceil(3) * 4,
        "The share link is too long"
    );
    ensure!(text.len() % 4 != 1, "The share link is cut");
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    for chunk in text.as_bytes().chunks(4) {
        let mut n = 0u32;
        for (i, c) in chunk.iter().enumerate() {
            let v = BASE64URL
                .iter()
                .position(|b| b == c)
                .context("The share link has a character that it cannot hold")?;
            n |= (v as u32) << (18 - 6 * i);
        }
        for i in 0..chunk.len() - 1 {
            out.push((n >> (16 - 8 * i)) as u8);
        }
    }
    Ok(out)
}

fn size_class(size: usize) -> Result<u8> {
    match size {
        effects::SIZE => Ok(0),
        effects::SIZE_WITH_LEVELS => Ok(1),
        _ => bail!("Unexpected GRF size {size}"),
    }
}

fn family_of(code: u8) -> Result<Family> {
    [Family::Gr3, Family::Gr4, Family::Gr4Monochrome]
        .into_iter()
        .find(|family| family.code() == code)
        .with_context(|| format!("Unknown camera line {code}"))
}

fn pack(words: &[u32; RECIPE_WORDS]) -> [u8; PACKED_WORDS] {
    let mut out = [0u8; PACKED_WORDS];
    for (w, word) in words.iter().enumerate() {
        for bit in 0..WORD_BITS {
            if word >> bit & 1 != 0 {
                let at = w * WORD_BITS + bit;
                out[at / 8] |= 1 << (at % 8);
            }
        }
    }
    out
}

fn unpack(bytes: &[u8]) -> [u32; RECIPE_WORDS] {
    let mut words = [0u32; RECIPE_WORDS];
    for (w, word) in words.iter_mut().enumerate() {
        for bit in 0..WORD_BITS {
            let at = w * WORD_BITS + bit;
            if bytes[at / 8] >> (at % 8) & 1 != 0 {
                *word |= 1 << bit;
            }
        }
    }
    words
}

fn put_tag(out: &mut Vec<u8>, tag: u8, value: &[u8]) {
    out.push(tag);
    put_varint(out, value.len() as u32);
    out.extend(value);
}

fn put_varint(out: &mut Vec<u8>, mut value: u32) {
    while value >= 0x80 {
        out.push(value as u8 | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

fn zigzag(value: i32) -> u32 {
    (value << 1 ^ value >> 31) as u32
}

fn unzigzag(value: u32) -> i32 {
    (value >> 1) as i32 ^ -((value & 1) as i32)
}

fn read2(bytes: &[u8], at: usize) -> [u8; 2] {
    [bytes[at], bytes[at + 1]]
}

/// A cursor over the bytes of a payload: each read checks the length.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Reader { bytes, at: 0 }
    }

    fn done(&self) -> bool {
        self.at == self.bytes.len()
    }

    fn rest(&self) -> &'a [u8] {
        &self.bytes[self.at..]
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        ensure!(self.bytes.len() - self.at >= n, "The share link is cut");
        let slice = &self.bytes[self.at..self.at + n];
        self.at += n;
        Ok(slice)
    }

    fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    fn varint(&mut self) -> Result<u32> {
        let mut value = 0u32;
        for shift in (0..35).step_by(7) {
            let byte = self.byte()?;
            value |= u32::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return Ok(value);
            }
        }
        bail!("The share link has a number that is too long")
    }
}

#[cfg(test)]
mod tests;
