//! The recipes of the running camera (`runtime/control_recipes.h`). The
//! recipes live in the App task, so each change applies at once, and the
//! camera saves the recipe file as after a change in MENU. A recipe is
//! found by its ID, which stays with it when it moves.
use super::{looks::EffectName, problem, try_lock, RequestContext, Resources, Result};
use crate::codec::{word, Codes, Page};
use crate::{
    api::Reply,
    camera_looks::recipe_name,
    changes::{Changed, Changes},
    protocol::{Problem, ProblemCode},
    route::RecipeRoute,
    runtime_backend::RuntimeBackend,
    Request,
};
use grkit_core::abi::*;
use grkit_core::recipes::{self, name_words, Family, Look, Recipe};
use grkit_protocol::recipes::{
    ImageControl, RecipeCounts, RecipeLimits, RecipeList, RecipeStatus, Skipped,
};
use serde_json::Value;

/// A recipe of the camera as its words give it.
struct Entry {
    id: u32,
    words: [u32; RECIPE_WORDS],
    name: Option<String>,
}
struct List {
    entries: Vec<Entry>,
    on: usize,
    current: Option<u32>,
    revision: u32,
    undo: u32,
    /// The native Image Control type of the camera, when it has settings.
    image_control: Option<u32>,
}

const CODES: Codes = Codes {
    list: "The recipe list",
    changed: "The camera does not list this recipe. Read the recipes again.",
    unsupported: "This camera has no recipes to manage.",
    invalid: None,
};
fn malformed() -> Problem {
    CODES.malformed()
}
/// The result of a recipe command, for the codes every command shares.
fn checked(result: u32, bytes: Vec<u8>) -> Result<Vec<u8>> {
    CODES.checked((result, bytes))
}

fn read_list(backend: &mut dyn RuntimeBackend) -> Result<List> {
    let mut entries = Vec::new();
    let last = CODES.read_pages(backend, CONTROL_RECIPES_READ, |bytes| {
        let header = |i: usize| word(bytes, 4 * i).ok_or_else(malformed);
        let (count, at, k) = (header(0)?, header(5)?, header(6)?);
        if at == 0 {
            entries.clear();
        }
        if count as usize > RECIPE_SLOTS
            || bytes.len() != CONTROL_RECIPES_HEADER + k as usize * CONTROL_RECIPE_ENTRY
        {
            return Err(malformed());
        }
        for i in 0..k as usize {
            let base = CONTROL_RECIPES_HEADER + i * CONTROL_RECIPE_ENTRY;
            let at = |w: usize| word(bytes, base + 4 * w).ok_or_else(malformed);
            let mut words = [0; RECIPE_WORDS];
            for (w, slot) in words.iter_mut().enumerate() {
                *slot = at(1 + w)?;
            }
            let name: Vec<u32> = (0..RECIPE_NAME_WORDS)
                .map(|w| at(1 + RECIPE_WORDS + w))
                .collect::<Result<_>>()?;
            entries.push(Entry {
                id: at(0)?,
                words,
                name: recipe_name(&name),
            });
        }
        Ok(Page {
            count,
            at,
            entries: k,
            revision: header(3)?,
        })
    })?;
    let header = |i: usize| word(&last, 4 * i).ok_or_else(malformed);
    let (on, current, revision, undo) = (header(1)?, header(2)?, header(3)?, header(4)?);
    let image_control = header(7)?.checked_sub(1);
    let current = (current != CONTROL_RECIPE_NONE)
        .then(|| entries.get(current as usize).map(|e| e.id))
        .flatten();
    Ok(List {
        entries,
        on: on as usize,
        current,
        revision,
        undo,
        image_control,
    })
}

impl Resources {
    /// A request of the recipes, with a method of its route that the
    /// service admitted (`api::Service`).
    pub fn handle_recipes(
        &self,
        route: &RecipeRoute,
        request: &Request,
        body: &[u8],
        context: &RequestContext<'_>,
        changes: &Changes,
    ) -> Reply {
        let result = (|| -> Result<Reply> {
            let family = context.family.ok_or_else(|| {
                problem(
                    503,
                    ProblemCode::CameraUnavailable,
                    "The camera model is not known yet.",
                )
            })?;
            let mut backend = try_lock(&self.backend)?;
            let names = self.effect_names(context);
            if request.method == "GET" {
                return Ok(list_reply(recipe_list(
                    &read_list(backend.as_mut())?,
                    family,
                    &names,
                    context,
                )));
            }
            let value: Value = if body.is_empty() {
                Value::Null
            } else {
                serde_json::from_slice(body).map_err(|_| {
                    problem(400, ProblemCode::InvalidJson, "The body is not valid JSON.")
                })?
            };
            let b = backend.as_mut();
            let mut outcome = Outcome::default();
            match (request.method.as_str(), route) {
                ("PATCH", RecipeRoute::Recipe(id)) => patch(b, *id, &value)?,
                ("DELETE", RecipeRoute::Recipe(id)) => {
                    let (result, bytes) = b.exchange(CONTROL_RECIPE_DELETE, &id.to_le_bytes())?;
                    checked(result, bytes)?;
                }
                (_, RecipeRoute::Order) => order(b, &value)?,
                (_, RecipeRoute::Undo) => {
                    let (result, bytes) = b.exchange(CONTROL_RECIPE_UNDO, &[])?;
                    if result == CONTROL_INVALID {
                        return Err(problem(
                            409,
                            ProblemCode::NothingToUndo,
                            "The camera has no recipe to undo.",
                        ));
                    }
                    let bytes = checked(result, bytes)?;
                    outcome.undo = Some(word(&bytes, 0).ok_or_else(malformed)?);
                }
                (_, RecipeRoute::Apply(id)) => outcome = apply(b, *id)?,
                (_, RecipeRoute::Collection) => outcome = add(b, family, &value)?,
                (_, RecipeRoute::Recipe(_)) => unreachable!("the route takes PATCH and DELETE"),
            }
            changes.note(Changed::Looks);
            let mut list = recipe_list(&read_list(b)?, family, &names, context);
            if let Some(undo) = outcome.undo {
                list.undo = undo;
            }
            list.applied = outcome.applied;
            list.skipped = outcome.skipped;
            list.added = outcome.added;
            Ok(list_reply(list))
        })();
        result.unwrap_or_else(Reply::problem)
    }
}

/// What a change adds to the list that it answers with.
#[derive(Default)]
struct Outcome {
    /// The undo steps after an undo, which the camera counts.
    undo: Option<u32>,
    applied: Option<u32>,
    skipped: Option<Skipped>,
    added: Option<u32>,
}

fn list_reply(list: RecipeList) -> Reply {
    Reply::json(
        200,
        serde_json::to_value(list).expect("the recipes serialize"),
    )
}

fn recipe_list(
    list: &List,
    family: Family,
    names: &[EffectName],
    context: &RequestContext<'_>,
) -> RecipeList {
    let recipes: Vec<Value> = list
        .entries
        .iter()
        .enumerate()
        .filter_map(|(slot, entry)| {
            let recipe =
                Recipe::from_words(entry.name.clone().unwrap_or_default(), family, entry.words)
                    .ok()?;
            let mut value = serde_json::to_value(&recipe).ok()?;
            let effect = match &recipe.look {
                Look::Effect { code, .. } => names.iter().find(|look| look.code == *code),
                _ => None,
            };
            let status = RecipeStatus {
                id: entry.id,
                name: entry.name.clone(),
                enabled: slot < list.on,
                current: list.current == Some(entry.id),
                effect_id: effect.map(|look| look.id.clone()),
                effect_name: effect.map(|look| look.name.clone()),
                // A Look on the card only does not apply (`recipe_look_missing`).
                ready: match recipe.look {
                    Look::Effect { .. } => effect.is_some_and(|look| !look.stored),
                    _ => true,
                },
                effect_stored: effect.is_some_and(|look| look.stored),
            };
            if let (Some(value), Value::Object(status)) =
                (value.as_object_mut(), serde_json::to_value(status).ok()?)
            {
                value.extend(status);
            }
            Some(value)
        })
        .collect();
    RecipeList {
        boot_id: context.boot_id.to_owned(),
        revision: list.revision,
        undo: list.undo,
        counts: RecipeCounts {
            listed: list.entries.len(),
            on: list.on,
        },
        limits: RecipeLimits {
            listed: RECIPE_SLOTS,
            on: RECIPE_ON_MAX,
        },
        recipes,
        image_control: list.image_control.map(|kind| ImageControl {
            kind: kind as usize,
        }),
        applied: None,
        skipped: None,
        added: None,
    }
}

fn patch(backend: &mut dyn RuntimeBackend, id: u32, value: &Value) -> Result<()> {
    let object = value.as_object().filter(|o| o.len() == 1).ok_or_else(|| {
        problem(
            422,
            ProblemCode::InvalidPatch,
            "Change one of enabled or name.",
        )
    })?;
    if let Some(enabled) = object.get("enabled") {
        let enabled = enabled
            .as_bool()
            .ok_or_else(|| problem(422, ProblemCode::InvalidPatch, "enabled is true or false."))?;
        let payload = [id.to_le_bytes(), u32::from(!enabled).to_le_bytes()].concat();
        let (result, bytes) = backend.exchange(CONTROL_RECIPE_TURN, &payload)?;
        if result == CONTROL_INVALID {
            return Err(Problem::new(
                409,
                ProblemCode::MenuFull,
                format!(
                    "The camera menu shows at most {RECIPE_ON_MAX} recipes. Turn one off first."
                ),
            ));
        }
        return checked(result, bytes).map(drop);
    }
    let name = match object.get("name") {
        Some(Value::Null) => String::new(),
        Some(Value::String(name)) if name.trim().is_empty() => String::new(),
        Some(Value::String(name)) => {
            let name = name.trim().to_owned();
            recipes::check_name(&name).map_err(|_| {
                Problem::new(
                    422,
                    ProblemCode::InvalidName,
                    format!("Use 1 to {RECIPE_NAME_CHARS} letters, digits, spaces, or symbols."),
                )
            })?;
            name
        }
        _ => {
            return Err(problem(
                422,
                ProblemCode::InvalidPatch,
                "Change one of enabled or name.",
            ))
        }
    };
    // The mailbox carries whole words: the name is NUL-padded.
    let mut payload = [id.to_le_bytes().as_slice(), name.as_bytes()].concat();
    payload.resize(payload.len().next_multiple_of(4), 0);
    let (result, bytes) = backend.exchange(CONTROL_RECIPE_RENAME, &payload)?;
    checked(result, bytes).map(drop)
}

fn order(backend: &mut dyn RuntimeBackend, value: &Value) -> Result<()> {
    let ids: Vec<u32> = value["ids"]
        .as_array()
        .and_then(|ids| {
            ids.iter()
                .map(|id| id.as_u64().and_then(|id| u32::try_from(id).ok()))
                .collect()
        })
        .ok_or_else(|| {
            problem(
                422,
                ProblemCode::InvalidOrder,
                "Send the IDs of the recipes that are on.",
            )
        })?;
    let payload: Vec<u8> = ids.iter().flat_map(|id| id.to_le_bytes()).collect();
    let (result, bytes) = backend.exchange(CONTROL_RECIPES_ORDER, &payload)?;
    if result == CONTROL_INVALID {
        return Err(problem(
            422,
            ProblemCode::InvalidOrder,
            "Each recipe that is on, once.",
        ));
    }
    checked(result, bytes).map(drop)
}

/// Apply as OK in ADJ does; the answer names the settings it left out.
fn apply(backend: &mut dyn RuntimeBackend, id: u32) -> Result<Outcome> {
    let (result, bytes) = backend.exchange(CONTROL_RECIPE_APPLY, &id.to_le_bytes())?;
    let bytes = checked(result, bytes)?;
    let outcome = word(&bytes, 0).ok_or_else(malformed)?;
    match outcome & 0xff {
        0 => {}
        1 => {
            return Err(problem(
                409,
                ProblemCode::RecipeLookMissing,
                "The Film Look of this recipe is not on the camera.",
            ))
        }
        _ => {
            return Err(problem(
                409,
                ProblemCode::RecipeUnsupported,
                "This camera does not have a setting of this recipe.",
            ))
        }
    }
    let modules = recipes::setting_modules()
        .into_iter()
        .enumerate()
        .filter(|(m, _)| outcome & (0x200 << m) != 0)
        .map(|(_, module)| module.to_owned())
        .collect();
    Ok(Outcome {
        applied: Some(id),
        skipped: Some(Skipped {
            grain: outcome & 0x100 != 0,
            modules,
        }),
        ..Outcome::default()
    })
}

/// The preset `{"preset": <id>}` for this camera family.
fn preset(family: Family, value: &Value) -> Result<Recipe> {
    let id = value["preset"]
        .as_str()
        .ok_or_else(|| problem(422, ProblemCode::InvalidPreset, "Name a preset."))?;
    recipes::presets()
        .into_iter()
        .find(|preset| preset.id == id)
        .and_then(|preset| preset.recipes.into_iter().find(|r| r.family == family))
        .ok_or_else(|| {
            problem(
                404,
                ProblemCode::PresetNotFound,
                "This camera has no preset with this ID.",
            )
        })
}

/// A whole recipe from the phone. It must be of this camera family; the
/// family tables check its values (`Recipe::words`). It comes on and shown in
/// ADJ: what the person who shared it hid or turned off is theirs.
fn shared(family: Family, value: &Value) -> Result<Recipe> {
    let mut recipe: Recipe = serde_json::from_value(value.clone())
        .map_err(|_| problem(422, ProblemCode::InvalidRecipe, "The recipe is not valid."))?;
    if recipe.family != family {
        return Err(problem(
            409,
            ProblemCode::RecipeFamily,
            "The recipe is for another camera line.",
        ));
    }
    recipe.enabled = true;
    recipe.hidden = false;
    Ok(recipe)
}

/// Add a recipe for this camera family: a preset of the site
/// (`{"preset": <id>}`), or a whole recipe that the phone sends
/// (`{"recipe": <recipe>}`), as one that another person shared.
fn add(backend: &mut dyn RuntimeBackend, family: Family, value: &Value) -> Result<Outcome> {
    let recipe = match value.get("recipe") {
        Some(recipe) if value.get("preset").is_none() => shared(family, recipe)?,
        Some(_) => {
            return Err(problem(
                422,
                ProblemCode::InvalidRecipe,
                "Send a preset or a recipe, not both.",
            ))
        }
        None => preset(family, value)?,
    };
    let words = recipe.words().map_err(|_| {
        problem(
            422,
            ProblemCode::InvalidRecipe,
            "The recipe does not fit this camera.",
        )
    })?;
    let payload: Vec<u8> = words
        .iter()
        .chain(name_words(&recipe.name).iter())
        .flat_map(|w| w.to_le_bytes())
        .collect();
    let list = read_list(backend)?;
    let (result, bytes) = backend.exchange(CONTROL_RECIPE_ADD, &payload)?;
    if result == CONTROL_INVALID && list.entries.len() >= RECIPE_SLOTS {
        return Err(Problem::new(
            409,
            ProblemCode::CardFull,
            format!("The card holds at most {RECIPE_SLOTS} recipes. Delete one first."),
        ));
    }
    let bytes = checked(result, bytes)?;
    Ok(Outcome {
        added: Some(word(&bytes, 0).ok_or_else(malformed)?),
        ..Outcome::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A camera with `recipes` (ID, words, name words), the first `on` on.
    struct Fake {
        recipes: Vec<(u32, [u32; RECIPE_WORDS], [u32; RECIPE_NAME_WORDS])>,
        on: usize,
        sent: Vec<(u32, Vec<u8>)>,
        answer: u32,
        /// The counts of changes of the next reads, else 9.
        revisions: Vec<u32>,
    }
    impl RuntimeBackend for Fake {
        fn exchange(&mut self, command: u32, payload: &[u8]) -> Result<(u32, Vec<u8>)> {
            self.sent.push((command, payload.to_vec()));
            if command != CONTROL_RECIPES_READ {
                return Ok((self.answer, 0x300u32.to_le_bytes().to_vec()));
            }
            let first = word(payload, 0).unwrap() as usize;
            let page: Vec<_> = self
                .recipes
                .iter()
                .skip(first)
                .take(CONTROL_RECIPES_PAGE)
                .collect();
            let mut words = vec![
                self.recipes.len() as u32,
                self.on as u32,
                1,
                if self.revisions.is_empty() {
                    9
                } else {
                    self.revisions.remove(0)
                },
                0,
                first as u32,
                page.len() as u32,
                // Negative Film (type 6) plus 1.
                7,
            ];
            for (id, w, name) in page {
                words.push(*id);
                words.extend(w);
                words.extend(name);
            }
            Ok((0, words.iter().flat_map(|w| w.to_le_bytes()).collect()))
        }
    }
    fn native_words() -> [u32; RECIPE_WORDS] {
        recipes::presets()
            .into_iter()
            .find(|p| p.id == "bennet-800")
            .unwrap()
            .recipes[0]
            .words()
            .unwrap()
    }
    fn fake(n: usize) -> Fake {
        Fake {
            recipes: (0..n as u32)
                .map(|i| {
                    (
                        100 + i,
                        native_words(),
                        name_words(if i == 0 { "Odd" } else { "" }),
                    )
                })
                .collect(),
            on: n.min(1),
            sent: Vec::new(),
            answer: 0,
            revisions: Vec::new(),
        }
    }

    #[test]
    fn the_list_reads_every_page_with_names_and_the_current_recipe() {
        let mut camera = fake(40);
        let list = read_list(&mut camera).unwrap();
        assert_eq!(
            (list.entries.len(), list.on, list.current),
            (40, 1, Some(101))
        );
        assert_eq!(camera.sent.len(), 2);
        assert_eq!(list.entries[0].name.as_deref(), Some("Odd"));
        assert_eq!(list.entries[1].name, None);
        // A list that changes between its pages is read again.
        let mut changing = fake(40);
        changing.revisions = vec![9, 10];
        assert_eq!(read_list(&mut changing).unwrap().entries.len(), 40);
        assert_eq!(changing.sent.len(), 4);
        let boot = "b";
        let context = RequestContext {
            boot_id: boot,
            card_id: Some("c".into()),
            root: std::path::Path::new("/"),
            slot: grkit_core::runtime::update::Slot::Base,
            release_keys: &[],
            family: Some(Family::Gr3),
        };
        let value = serde_json::to_value(recipe_list(&list, Family::Gr3, &[], &context)).unwrap();
        assert_eq!(value["recipes"][0]["enabled"], true);
        assert_eq!(value["recipes"][1]["enabled"], false);
        assert_eq!(value["recipes"][1]["current"], true);
        assert_eq!(value["recipes"][0]["look"]["kind"], "native");
        assert_eq!(value["imageControl"]["type"], 6);
    }

    #[test]
    fn changes_map_their_results() {
        let mut camera = fake(1);
        camera.answer = CONTROL_INVALID;
        let full = patch(&mut camera, 100, &json!({"enabled": true})).unwrap_err();
        assert_eq!(full.code, ProblemCode::MenuFull);
        assert_eq!(
            camera.sent[0].1,
            [100u32.to_le_bytes(), 0u32.to_le_bytes()].concat()
        );
        camera.answer = CONTROL_BUSY;
        assert_eq!(
            patch(&mut camera, 100, &json!({"name": "Street"}))
                .unwrap_err()
                .code,
            ProblemCode::CameraBusy
        );
        // NUL-padded to whole words.
        assert_eq!(
            camera.sent[1].1,
            [100u32.to_le_bytes().as_slice(), b"Street\0\0"].concat()
        );
        assert_eq!(
            patch(&mut camera, 100, &json!({"name": "日本"}))
                .unwrap_err()
                .code,
            ProblemCode::InvalidName
        );
        camera.answer = 0;
        let skipped = apply(&mut camera, 100).unwrap().skipped.unwrap();
        assert!(skipped.grain);
        assert_eq!(skipped.modules.len(), 1);
    }

    #[test]
    fn a_shared_recipe_adds_on_and_shown_on_its_camera_line_only() {
        let mut camera = fake(1);
        let mut recipe = recipes::presets()
            .into_iter()
            .find(|p| p.id == "bennet-800")
            .unwrap()
            .recipes[0]
            .clone();
        let family = recipe.family;
        let words: Vec<u8> = recipe
            .words()
            .unwrap()
            .iter()
            .flat_map(|w| w.to_le_bytes())
            .collect();
        // What the sender hid or turned off does not come with the recipe.
        recipe.enabled = false;
        recipe.hidden = true;
        let added = add(&mut camera, family, &json!({ "recipe": recipe })).unwrap();
        assert_eq!(added.added, Some(0x300));
        let (command, payload) = camera.sent.last().unwrap();
        assert_eq!(*command, CONTROL_RECIPE_ADD);
        assert_eq!(payload[..4 * RECIPE_WORDS], words[..]);
        let other = if family == Family::Gr3 {
            Family::Gr4
        } else {
            Family::Gr3
        };
        let code = |camera: &mut Fake, family, body: Value| {
            add(camera, family, &body).map(drop).unwrap_err().code
        };
        assert_eq!(
            code(&mut camera, other, json!({ "recipe": recipe })),
            ProblemCode::RecipeFamily
        );
        let mut named = serde_json::to_value(&recipe).unwrap();
        named["name"] = json!("日本");
        assert_eq!(
            code(&mut camera, family, json!({ "recipe": named })),
            ProblemCode::InvalidRecipe
        );
        assert_eq!(
            code(
                &mut camera,
                family,
                json!({ "recipe": recipe, "preset": "bennet-800" })
            ),
            ProblemCode::InvalidRecipe
        );
        assert_eq!(
            code(&mut camera, family, json!({ "recipe": 1 })),
            ProblemCode::InvalidRecipe
        );
    }

    #[test]
    fn a_recipe_whose_look_is_on_the_card_only_is_not_ready() {
        let preset = recipes::presets()
            .into_iter()
            .find(|p| p.id == "cinestill-800t")
            .unwrap();
        let recipe = &preset.recipes[0];
        let list = List {
            entries: vec![Entry {
                id: 7,
                words: recipe.words().unwrap(),
                name: None,
            }],
            on: 1,
            current: None,
            revision: 0,
            undo: 0,
            image_control: None,
        };
        let id = "vision3-500t-supra-v1";
        let mut names = [EffectName {
            code: recipes::effect_code(id),
            id: id.into(),
            name: "Vision3".into(),
            stored: true,
        }];
        let context = RequestContext {
            boot_id: "b",
            card_id: Some("c".into()),
            root: std::path::Path::new("/"),
            slot: grkit_core::runtime::update::Slot::Base,
            release_keys: &[],
            family: Some(recipe.family),
        };
        let item = |names: &[EffectName]| {
            recipe_list(&list, recipe.family, names, &context).recipes[0].clone()
        };
        let stored = item(&names);
        assert_eq!(
            (
                &stored["effectName"],
                &stored["ready"],
                &stored["effectStored"]
            ),
            (&json!("Vision3"), &json!(false), &json!(true))
        );
        names[0].stored = false;
        let on_camera = item(&names);
        assert_eq!(
            (&on_camera["ready"], &on_camera["effectStored"]),
            (&json!(true), &json!(false))
        );
    }

    #[test]
    fn names_pack_seven_bits_per_character() {
        assert_eq!(
            recipe_name(&name_words("Bennet 800")).as_deref(),
            Some("Bennet 800")
        );
        assert_eq!(recipe_name(&name_words("")), None);
    }
}
