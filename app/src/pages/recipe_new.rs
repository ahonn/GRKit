//! New Recipe: a recipe of settings that the person chooses, one by one,
//! for the line of the connected camera. A setting left at Keep Camera
//! Setting does not change when the recipe goes on the camera.

use std::rc::Rc;

use nsh_base::input;
use nsh_core::element::header::HeaderItem;
use nsh_core::prelude::*;

use grkit_core::native::{
    self, COLOR_TEMPERATURE_MODE, CORRECTIONS, ISO_STEPS, LEVEL_COUNT, PARAMETERS, TYPES,
    WHITE_BALANCE,
};
use grkit_core::recipes::{
    Border, EXPOSURE_THIRDS_MAX, Exposure, Family, Glow, Grain, Look, Metering, NativeLook, Nd,
    Recipe, WhiteBalance, effect_code,
};

use crate::domain::looks::valid_name;
use crate::domain::recipes::{fn_adjustment, fn_values};
use crate::pages::kit::{Inset, SETTING_ICON, module_icon, page_body, section};
use crate::pages::recipe_text::{CORRECTION_ICONS, LEVEL_ICONS, signed};
use crate::store::{AppState, native_type_name};
use crate::strings::tr;
use crate::ui::setting_icons::{self as icons, setting_icon};
use crate::ui::ty::text;
use crate::ui::{
    Choice, Choices, ListRow, PageTitle, SECTION_RADIUS, cover_thumb, list_note, list_row, token,
};

/// The stored value of a white balance shift that shifts nothing.
const NO_SHIFT: u8 = 14;
/// The color temperature that a recipe of another mode holds.
const KELVIN: u32 = 5500;

pub fn new_recipe_page(app: AppState, on_dismiss: impl Fn() + 'static) -> impl IntoElement {
    let family = app.recipe_family().unwrap_or(Family::Gr3);
    let draft = signal(blank(family));
    let look_id: Signal<Option<String>> = signal(None);
    let name = signal(String::new());
    let ready = move || {
        let name = name.get();
        (name.is_empty() || valid_name(&name))
            && !app.new_recipe_adding()
            && (look_id.get().is_some() || !matches!(draft.get().look, Look::Effect { .. }))
    };
    let add = move || {
        let mut recipe = draft.get();
        recipe.name = name.get();
        app.add_new_recipe(recipe, look_id.get());
    };
    let camera = app
        .status()
        .map(|s| s.camera.model.display_name().to_owned())
        .unwrap_or_default();
    crate::ui::app_page()
        .page_title(tr("recipes.new_recipe", &[]), false)
        .on_dismiss(on_dismiss)
        .header_right_items(move || {
            vec![
                HeaderItem::new(tr("looks.add_action", &[]))
                    .key("add")
                    .disabled(!ready())
                    .on_press(add),
            ]
        })
        .header_right(dynamic(move || {
            if app.new_recipe_adding() {
                return crate::ui::header_text_busy(tr("looks.add_action", &[]));
            }
            crate::ui::header_text_enabled(tr("looks.add_action", &[]), ready(), add)
        }))
        .child(page_body(
            Inset::List,
            view()
                .gap(px(24.0))
                .child(name_section(name, camera))
                .child(dynamic(move || settings(app, family, draft, look_id))),
        ))
}

/// A recipe that keeps every setting of the camera, on the first Image
/// Control type of `family`.
fn blank(family: Family) -> Recipe {
    Recipe {
        name: String::new(),
        family,
        look: native_look(family, types(family).first().copied().unwrap_or(0)),
        grain: None,
        grain_style: None,
        grain_tone: None,
        dust: None,
        glow: None,
        border: None,
        white_balance: None,
        corrections: [None; 4],
        exposure: Exposure {
            compensation: None,
            iso_limit: None,
            metering: None,
            nd: None,
        },
        enabled: true,
        hidden: false,
        number: 0,
        id: 0,
        later_settings: None,
    }
}

/// Image Control type `image_type` with its levels at 0, and the
/// settings that the page does not offer at the camera's values for them
/// (`native::unset_value`).
fn native_look(family: Family, image_type: usize) -> Look {
    let keys = type_keys(family, image_type);
    let value = |key: &str| {
        if keys.contains(&key) {
            native::unset_value(family.native(), image_type, key)
        } else {
            0
        }
    };
    let tone = keys
        .iter()
        .find(|key| key.starts_with("ColorTone"))
        .map_or(0, |key| value(key));
    Look::Native(NativeLook {
        image_type,
        levels: [4; LEVEL_COUNT],
        tone,
        intensity: value("HdrIntense"),
        filter: value("FilterEffectCustom"),
        grain_strength: 0,
        grain_size: 0,
        solarization: value("SolarizationType"),
    })
}

/// The Image Control types of `family`, in the camera's order.
fn types(family: Family) -> Vec<usize> {
    TYPES
        .iter()
        .enumerate()
        .filter(|(_, t)| {
            t.monochrome == family.monochrome() && t.families[family.native() as usize].is_some()
        })
        .map(|(i, _)| i)
        .collect()
}

/// The parameters of type `image_type` in `family`.
fn type_keys(family: Family, image_type: usize) -> &'static [&'static str] {
    TYPES[image_type].families[family.native() as usize].map_or(&[], |(_, keys)| keys)
}

fn name_section(name: Signal<String>, camera: String) -> impl IntoElement {
    let field = view()
        .flex_row()
        .items_center()
        .gap_3()
        .min_h(px(50.0))
        .px_4()
        .child(
            text(tr("looks.name", &[]))
                .w(px(96.0))
                .text_size(px(crate::ui::ty::BODY)),
        )
        .child(
            input()
                .flex_1()
                .value(move || name.get())
                .placeholder(tr("recipes.name_auto", &[]))
                .max_length(crate::domain::looks::NAME_MAX as u32)
                .auto_correct(false)
                .auto_capitalize(AutoCapitalize::None)
                .label(tr("looks.name", &[]))
                .text_size(px(crate::ui::ty::BODY))
                .on_change(move |text: &str| name.set(text.trim().to_owned())),
        );
    view()
        .gap_2()
        .child(
            view()
                .rounded(px(SECTION_RADIUS))
                .overflow_hidden()
                .bg(move || token("list-card"))
                .child(field),
        )
        .child(dynamic(move || {
            let typed = name.get();
            let invalid = !typed.is_empty() && !valid_name(&typed);
            let note = if invalid {
                tr("recipes.name_note", &[])
            } else {
                tr("recipes.made_for", &[("camera", &camera)])
            };
            list_note(note).px_4().text_color(move || {
                if invalid {
                    token("destructive-text")
                } else {
                    token("list-secondary")
                }
            })
        }))
}

/// The sections of the settings, as the recipe holds them now.
fn settings(
    app: AppState,
    family: Family,
    draft: Signal<Recipe>,
    look_id: Signal<Option<String>>,
) -> impl IntoElement {
    let recipe = draft.get();
    let edit = move |change: &dyn Fn(&mut Recipe)| draft.update(|r| change(r));
    let edit = Rc::new(edit);
    let keep = tr("recipes.keep", &[]);
    let mono = family.monochrome();

    let mut style: Vec<AnyElement> = vec![look_row(app, family, &recipe, draft, look_id)];
    match &recipe.look {
        Look::Native(look) => {
            let keys = type_keys(family, look.image_type);
            let shown: Vec<usize> = (0..LEVEL_COUNT)
                .filter(|&i| keys.contains(&PARAMETERS[i].key))
                .collect();
            for i in shown {
                let edit = edit.clone();
                style.push(scale_row(
                    tr(&format!("recipes.level.{i}"), &[]),
                    LEVEL_ICONS[i],
                    look.levels[i] as i8 - 4,
                    Rc::new(move |value: i8| {
                        edit(&|r| {
                            if let Look::Native(native) = &mut r.look {
                                native.levels[i] = (value + 4) as u8;
                            }
                        })
                    }),
                ));
            }
            if keys.contains(&"Particle") {
                let edit = edit.clone();
                let strength = look.grain_strength;
                style.push(
                    pick_row(
                        tr("recipes.native_grain", &[]),
                        glyph(icons::NATIVE_GRAIN),
                        (0..=3)
                            .map(|v| {
                                (
                                    v.to_string(),
                                    tr(&format!("recipes.glow.{v}"), &[]),
                                    v == strength,
                                )
                            })
                            .collect(),
                        move |id| {
                            let Ok(v) = id.parse::<u8>() else { return };
                            edit(&|r| {
                                if let Look::Native(native) = &mut r.look {
                                    native.grain_strength = v;
                                }
                            })
                        },
                    )
                    .into_row(false),
                );
            }
        }
        Look::Effect { adjustments, .. } => {
            let defaults = look_id.get().and_then(|id| app.look_fn_defaults(&id));
            match defaults {
                None => style.push(
                    list_row(tr("loading.reading", &[]))
                        .busy(true)
                        .into_row(false),
                ),
                Some(defaults) => {
                    let values = fn_values(adjustments, &defaults);
                    for (i, value) in values.into_iter().enumerate() {
                        let edit = edit.clone();
                        style.push(scale_row(
                            tr(&format!("recipes.level.{i}"), &[]),
                            LEVEL_ICONS[i],
                            value,
                            Rc::new(move |value: i8| {
                                edit(&|r| {
                                    if let Look::Effect { adjustments, .. } = &mut r.look {
                                        adjustments[i] = fn_adjustment(value, defaults[i]);
                                    }
                                })
                            }),
                        ));
                    }
                }
            }
        }
        Look::Kept | Look::Off => {}
    }

    // GRKit Grain.
    {
        let edit = edit.clone();
        let level = recipe.grain.map(|g| g.level);
        let mut choices = vec![("keep".to_owned(), keep.clone(), level.is_none())];
        choices.extend((0..=4).map(|v| {
            (
                v.to_string(),
                tr(&format!("recipes.grain.{v}"), &[]),
                level == Some(v),
            )
        }));
        style.push(
            pick_row(
                tr("recipes.grain", &[]),
                module_icon(app, "GRAIN", &tr("recipes.grain", &[])),
                choices,
                move |id| {
                    let level = id.parse::<u8>().ok();
                    edit(&|r| {
                        r.grain = level.map(|level| Grain { level, size: 0 });
                        r.grain_style = None;
                        r.grain_tone = None;
                        // The dust is kept with Grain, as Grain is.
                        if level.is_none() {
                            r.dust = None;
                        }
                    })
                },
            )
            .into_row(false),
        );
    }
    // Dust & Scratches, which a recipe keeps with Grain, also with its level
    // Off. Off, the default, is no dust in the recipe.
    if recipe.grain.is_some() && app.camera_has_setting("DUST", "LEVEL") {
        let edit = edit.clone();
        let dust = recipe.dust.unwrap_or(0);
        let name = tr("recipes.dust", &[]);
        let choices = (0..=3)
            .map(|v| {
                (
                    v.to_string(),
                    tr(&format!("recipes.dust.{v}"), &[]),
                    dust == v,
                )
            })
            .collect();
        style.push(
            pick_row(
                name.clone(),
                module_icon(app, "DUST", &name),
                choices,
                move |id| {
                    let Ok(dust) = id.parse::<u8>() else { return };
                    edit(&|r| r.dust = (dust > 0).then_some(dust))
                },
            )
            .into_row(false),
        );
    }
    // Bloom, Halation, and Softness: Glow holds all, or keeps all.
    for part in ["bloom", "halation", "softness"] {
        if part == "softness" && !app.camera_has_setting("GLOW", "SOFTNESS") {
            continue;
        }
        let edit = edit.clone();
        let current = recipe.glow.map(|g| match part {
            "bloom" => g.bloom,
            "halation" => g.halation,
            _ => g.softness.unwrap_or(0),
        });
        let name = tr(&format!("recipes.{part}"), &[]);
        let mut choices = vec![("keep".to_owned(), keep.clone(), current.is_none())];
        choices.extend((0..=3).map(|v| {
            (
                v.to_string(),
                tr(&format!("recipes.glow.{v}"), &[]),
                current == Some(v),
            )
        }));
        style.push(
            pick_row(
                name.clone(),
                module_icon(app, "GLOW", &name),
                choices,
                move |id| {
                    let value = id.parse::<u8>().ok();
                    edit(&|r| {
                        r.glow = value.map(|v| {
                            let mut glow = r.glow.unwrap_or(Glow {
                                bloom: 0,
                                halation: 0,
                                halation_color: (!mono).then_some(0),
                                halation_size: None,
                                softness: None,
                            });
                            match part {
                                "bloom" => glow.bloom = v,
                                "halation" => {
                                    glow.halation = v;
                                    // A recipe holds a size only with Halation.
                                    if v == 0 {
                                        glow.halation_size = None;
                                    }
                                }
                                // Off, the default, is no softness in the recipe.
                                _ => glow.softness = (v > 0).then_some(v),
                            }
                            glow
                        });
                    })
                },
            )
            .into_row(false),
        );
    }
    // The size of Halation. Medium, the default, is no size in the recipe.
    if let Some(glow) = recipe
        .glow
        .filter(|g| g.halation > 0 && app.camera_has_setting("GLOW", "HALATION_SIZE"))
    {
        let edit = edit.clone();
        let size = glow.halation_size.unwrap_or(MEDIUM);
        let name = tr("recipes.halation_size", &[]);
        let choices = (0..=2)
            .map(|v| {
                (
                    v.to_string(),
                    tr(&format!("recipes.size.{v}"), &[]),
                    size == v,
                )
            })
            .collect();
        style.push(
            pick_row(
                name.clone(),
                module_icon(app, "GLOW", &name),
                choices,
                move |id| {
                    let Ok(size) = id.parse::<u8>() else { return };
                    edit(&|r| {
                        if let Some(glow) = &mut r.glow {
                            glow.halation_size = (size != MEDIUM).then_some(size);
                        }
                    })
                },
            )
            .into_row(false),
        );
    }
    {
        let edit = edit.clone();
        let current = recipe.border.map(|b| b.style);
        let name = tr("recipes.border", &[]);
        let mut choices = vec![("keep".to_owned(), keep.clone(), current.is_none())];
        choices.extend((0..=3).map(|v| {
            (
                v.to_string(),
                tr(&format!("recipes.border.{v}"), &[]),
                current == Some(v),
            )
        }));
        style.push(
            pick_row(
                name.clone(),
                module_icon(app, "BORDER", &name),
                choices,
                move |id| {
                    let style = id.parse::<u8>().ok();
                    edit(&|r| r.border = style.map(|style| Border { style, color: None }))
                },
            )
            .into_row(true),
        );
    }

    let mut sections = vec![group(tr("recipes.style", &[]), style, None)];
    if !mono {
        sections.push(group(
            tr("recipes.white_balance", &[]),
            white_balance(family, &recipe, edit.clone(), &keep),
            None,
        ));
    }
    sections.push(group(
        tr("recipes.corrections", &[]),
        corrections(&recipe, edit.clone(), &keep),
        None,
    ));
    sections.push(group(
        tr("recipes.exposure", &[]),
        exposure(family, &recipe, edit, &keep),
        Some(tr("recipes.keep_note", &[])),
    ));
    view().gap(px(24.0)).children(sections)
}

type Edit = Rc<dyn Fn(&dyn Fn(&mut Recipe))>;

/// The Halation size of a recipe without one.
const MEDIUM: u8 = 1;

/// The look of the recipe: Unchanged, Film Look Off, a Film Look
/// of the camera or an Image Control type, from a menu of two submenus.
fn look_row(
    app: AppState,
    family: Family,
    recipe: &Recipe,
    draft: Signal<Recipe>,
    look_id: Signal<Option<String>>,
) -> AnyElement {
    let chosen = look_id.get();
    let looks: Vec<crate::domain::Look> = app
        .looks_snapshot()
        .map(|s| s.looks.into_iter().filter(|l| !l.stored).collect())
        .unwrap_or_default();
    let look = chosen
        .as_deref()
        .and_then(|id| looks.iter().find(|l| l.id == id));
    let (value, icon): (String, AnyElement) = match &recipe.look {
        Look::Native(native) => (
            native_type_name(native.image_type),
            crate::ui::image_control_tile(native.image_type, SETTING_ICON, false),
        ),
        Look::Effect { .. } => match look {
            Some(look) => (
                look.name.clone(),
                cover_thumb(&look.shown_cover(), SETTING_ICON, false),
            ),
            None => (String::new(), glyph(icons::EXPOSURE)),
        },
        Look::Kept => (tr("recipes.keep", &[]), glyph(icons::EXPOSURE)),
        Look::Off => (tr("recipes.look_off", &[]), glyph(icons::EXPOSURE)),
    };
    let image_type = match &recipe.look {
        Look::Native(native) => Some(native.image_type),
        _ => None,
    };
    let mut choices = vec![Choice::section(vec![
        Choice::new("kept", tr("recipes.keep", &[])).checked(recipe.look == Look::Kept),
        Choice::new("off", tr("recipes.look_off", &[])).checked(recipe.look == Look::Off),
    ])];
    if !looks.is_empty() {
        let film = looks
            .iter()
            .map(|l| {
                Choice::new(format!("look:{}", l.id), l.name.clone())
                    .checked(chosen.as_deref() == Some(l.id.as_str()))
            })
            .collect();
        let mut submenu = Choice::submenu("film", tr("recipes.film_look", &[]), film);
        if let Some(look) = look {
            submenu = submenu.value(look.name.clone());
        }
        choices.push(submenu);
    }
    let native = types(family)
        .into_iter()
        .map(|i| {
            Choice::new(format!("type:{i}"), native_type_name(i)).checked(image_type == Some(i))
        })
        .collect();
    let mut submenu = Choice::submenu("native", tr("recipes.image_control", &[]), native);
    if let Some(i) = image_type {
        submenu = submenu.value(native_type_name(i));
    }
    choices.push(submenu);
    let menu = Choices::new(tr("recipes.look", &[]), choices, move |id| {
        let (look, effect) = if id == "kept" {
            (Look::Kept, None)
        } else if id == "off" {
            (Look::Off, None)
        } else if let Some(effect) = id.strip_prefix("look:") {
            let look = Look::Effect {
                code: effect_code(effect),
                adjustments: [0; 9],
                keep_color: 0,
            };
            (look, Some(effect.to_owned()))
        } else if let Some(Ok(i)) = id.strip_prefix("type:").map(str::parse::<usize>) {
            (native_look(family, i), None)
        } else {
            return;
        };
        look_id.set(effect);
        draft.update(|r| r.look = look);
    });
    list_row(tr("recipes.look", &[]))
        .leading(leading(icon))
        .value(value)
        .menu(menu)
        .into_row(false)
}

fn white_balance(family: Family, recipe: &Recipe, edit: Edit, keep: &str) -> Vec<AnyElement> {
    let current = recipe.white_balance;
    let mut choices = vec![("keep".to_owned(), keep.to_owned(), current.is_none())];
    choices.extend(
        native::mode_labels(family.native())
            .into_iter()
            .enumerate()
            .filter(|(i, label)| label.is_some() && *i != COLOR_TEMPERATURE_MODE)
            .map(|(i, _)| {
                (
                    i.to_string(),
                    tr(&format!("recipes.wb.{i}"), &[]),
                    current.is_some_and(|wb| wb.mode == i),
                )
            }),
    );
    let mode_edit = edit.clone();
    let shifts = current.filter(|wb| WHITE_BALANCE[wb.mode].shifts);
    let mut rows = vec![
        pick_row(
            tr("recipes.wb_mode", &[]),
            glyph(icons::WHITE_BALANCE),
            choices,
            move |id| {
                let mode = id.parse::<usize>().ok();
                mode_edit(&|r| {
                    r.white_balance = mode.map(|mode| {
                        let shift = r.white_balance.filter(|_| WHITE_BALANCE[mode].shifts);
                        WhiteBalance {
                            mode,
                            shift_ba: shift.map_or(NO_SHIFT, |wb| wb.shift_ba),
                            shift_gm: shift.map_or(NO_SHIFT, |wb| wb.shift_gm),
                            kelvin: KELVIN,
                        }
                    })
                })
            },
        )
        .into_row(shifts.is_none()),
    ];
    if let Some(wb) = shifts {
        for (gm, value) in [(false, wb.shift_ba), (true, wb.shift_gm)] {
            let edit = edit.clone();
            rows.push(stepper_row(
                if gm { "G/M" } else { "A/B" }.to_owned(),
                value,
                2 * NO_SHIFT,
                NO_SHIFT,
                Rc::new(move |v: u8| {
                    edit(&|r| {
                        if let Some(wb) = &mut r.white_balance {
                            if gm {
                                wb.shift_gm = v;
                            } else {
                                wb.shift_ba = v;
                            }
                        }
                    })
                }),
                gm,
            ));
        }
    }
    rows
}

fn corrections(recipe: &Recipe, edit: Edit, keep: &str) -> Vec<AnyElement> {
    CORRECTIONS
        .iter()
        .enumerate()
        .map(|(i, correction)| {
            let current = recipe.corrections[i];
            let mut choices = vec![("keep".to_owned(), keep.to_owned(), current.is_none())];
            choices.extend(correction.labels.values().map(|(label, stored)| {
                (
                    stored.to_string(),
                    tr(&format!("recipes.value.{label}"), &[]),
                    current.map(u32::from) == Some(stored),
                )
            }));
            let edit = edit.clone();
            pick_row(
                tr(&format!("recipes.correction.{i}"), &[]),
                glyph(CORRECTION_ICONS[i]),
                choices,
                move |id| {
                    let value = id.parse::<u8>().ok();
                    edit(&|r| r.corrections[i] = value)
                },
            )
            .into_row(i == CORRECTIONS.len() - 1)
        })
        .collect()
}

fn exposure(family: Family, recipe: &Recipe, edit: Edit, keep: &str) -> Vec<AnyElement> {
    let e = recipe.exposure;
    let keep_choice = |held: bool| ("keep".to_owned(), keep.to_owned(), held);

    let mut compensation = vec![keep_choice(e.compensation.is_none())];
    compensation.extend((-EXPOSURE_THIRDS_MAX..=EXPOSURE_THIRDS_MAX).map(|thirds| {
        (
            thirds.to_string(),
            thirds_words(thirds),
            e.compensation == Some(thirds),
        )
    }));
    let mut iso = vec![keep_choice(e.iso_limit.is_none())];
    iso.extend(
        ISO_STEPS
            .iter()
            .filter(|&&step| step <= family.native().iso_max())
            .map(|step| {
                (
                    step.to_string(),
                    step.to_string(),
                    e.iso_limit == Some(*step),
                )
            }),
    );
    let meterings = [
        (Metering::Multi, "multi"),
        (Metering::Center, "center"),
        (Metering::Spot, "spot"),
        (Metering::Highlight, "highlight"),
    ];
    let mut metering = vec![keep_choice(e.metering.is_none())];
    metering.extend(meterings.iter().map(|(m, key)| {
        (
            (*key).to_owned(),
            tr(&format!("recipes.metering.{key}"), &[]),
            e.metering == Some(*m),
        )
    }));
    let nds = [(Nd::Auto, "Auto"), (Nd::On, "On"), (Nd::Off, "Off")];
    let mut nd = vec![keep_choice(e.nd.is_none())];
    nd.extend(nds.iter().map(|(n, label)| {
        (
            (*label).to_owned(),
            tr(&format!("recipes.value.{label}"), &[]),
            e.nd == Some(*n),
        )
    }));

    let (e1, e2, e3, e4) = (edit.clone(), edit.clone(), edit.clone(), edit);
    vec![
        pick_row(
            tr("recipes.compensation", &[]),
            glyph(icons::EXPOSURE),
            compensation,
            move |id| {
                let value = id.parse::<i8>().ok();
                e1(&|r| r.exposure.compensation = value)
            },
        )
        .into_row(false),
        pick_row(
            tr("recipes.iso_limit", &[]),
            glyph(icons::ISO),
            iso,
            move |id| {
                let value = id.parse::<u32>().ok();
                e2(&|r| r.exposure.iso_limit = value)
            },
        )
        .into_row(false),
        pick_row(
            tr("recipes.metering", &[]),
            glyph(icons::METERING),
            metering,
            move |id| {
                let value = meterings
                    .iter()
                    .find(|(_, key)| *key == id)
                    .map(|(m, _)| *m);
                e3(&|r| r.exposure.metering = value)
            },
        )
        .into_row(false),
        pick_row(tr("recipes.nd", &[]), glyph(icons::ND), nd, move |id| {
            let value = nds.iter().find(|(_, label)| *label == id).map(|(n, _)| *n);
            e4(&|r| r.exposure.nd = value)
        })
        .into_row(true),
    ]
}

/// Exposure compensation in thirds of a stop, as the camera shows it.
fn thirds_words(thirds: i8) -> String {
    if thirds == 0 {
        "0".to_owned()
    } else {
        format!("{:+.1}", f32::from(thirds) / 3.0)
    }
}

/// A section of rows under `title`, with `footer` under it.
fn group(title: String, rows: Vec<AnyElement>, footer: Option<String>) -> AnyElement {
    section(
        title,
        || false,
        view()
            .rounded(px(SECTION_RADIUS))
            .overflow_hidden()
            .bg(move || token("list-card"))
            .children(rows),
        footer,
    )
    .into_element()
}

/// The icon of a setting at the start of its row.
fn glyph(icon: &'static str) -> AnyElement {
    setting_icon(icon, SETTING_ICON - 4.0)
}

fn leading(icon: AnyElement) -> View {
    view()
        .size(px(SETTING_ICON))
        .items_center()
        .justify_center()
        .child(icon)
}

/// A row whose value is one of `choices` (ID, words, chosen) from a menu.
fn pick_row(
    name: String,
    icon: AnyElement,
    choices: Vec<(String, String, bool)>,
    pick: impl Fn(&str) + 'static,
) -> ListRow {
    let value = choices
        .iter()
        .find(|(_, _, chosen)| *chosen)
        .map(|(_, words, _)| words.clone())
        .unwrap_or_default();
    let menu = Choices::new(
        name.clone(),
        choices
            .into_iter()
            .map(|(id, words, chosen)| Choice::new(id, words).checked(chosen))
            .collect(),
        pick,
    );
    list_row(name)
        .leading(leading(icon))
        .value(value)
        .menu(menu)
}

/// The line under a row, from where its words start.
fn separator() -> View {
    view()
        .absolute()
        .left(px(16.0 + SETTING_ICON + 12.0))
        .right(px(0.0))
        .bottom(px(0.0))
        .h(px(0.5))
        .bg(move || token("list-separator"))
}

/// A round button of a scale or a stepper.
fn round_button(
    words: &'static str,
    label: String,
    enabled: bool,
    press: impl Fn() + 'static,
) -> View {
    view()
        .size(px(30.0))
        .rounded_full()
        .items_center()
        .justify_center()
        .bg(move || token("list-background"))
        .opacity(if enabled { 1.0 } else { 0.35 })
        .role(AccessibilityRole::Button)
        .label(label)
        .child(
            text(words)
                .text_size(px(crate::ui::ty::HEADLINE))
                .font_weight(FontWeight::SEMIBOLD),
        )
        .when(enabled, |v| v.on_press(press))
}

/// A level of -4 to +4: its name and value, then −, the nine steps to tap,
/// and +.
fn scale_row(name: String, icon: &'static str, value: i8, set: Rc<dyn Fn(i8)>) -> AnyElement {
    let words = if value > 0 {
        format!("+{value}")
    } else {
        value.to_string()
    };
    let steps = (-4..=4)
        .map(|step: i8| {
            let set = set.clone();
            let on = step == value;
            let size = if on {
                12.0
            } else if step == 0 {
                7.0
            } else {
                5.0
            };
            view()
                .size(px(28.0))
                .items_center()
                .justify_center()
                .role(AccessibilityRole::Button)
                .label(format!("{name} {step}"))
                .on_press(move || set(step))
                .child(view().size(px(size)).rounded_full().bg(move || {
                    if on {
                        token("tint")
                    } else if step == 0 {
                        token("list-secondary")
                    } else {
                        token("list-separator")
                    }
                }))
                .into_element()
        })
        .collect::<Vec<_>>();
    let (less, more) = (set.clone(), set);
    view()
        .pl_4()
        .pr_4()
        .py(px(10.0))
        .gap(px(6.0))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_3()
                .child(leading(glyph(icon)))
                .child(
                    text(name.clone())
                        .flex_1()
                        .text_size(px(crate::ui::ty::BODY)),
                )
                .child(
                    text(words)
                        .text_size(px(crate::ui::ty::BODY))
                        .text_color(move || token("list-secondary")),
                ),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .pl(px(SETTING_ICON + 12.0))
                .gap(px(4.0))
                .child(round_button(
                    "−",
                    format!("{name} −"),
                    value > -4,
                    move || less(value - 1),
                ))
                .child(view().flex_1().flex_row().justify_between().children(steps))
                .child(round_button(
                    "+",
                    format!("{name} +"),
                    value < 4,
                    move || more(value + 1),
                )),
        )
        .child(separator())
        .into_element()
}

/// A white balance shift of 0 to `max` stored, `zero` in the middle: its
/// name and signed value, with − and +.
fn stepper_row(
    name: String,
    value: u8,
    max: u8,
    zero: u8,
    set: Rc<dyn Fn(u8)>,
    last: bool,
) -> AnyElement {
    let (less, more) = (set.clone(), set);
    view()
        .flex_row()
        .items_center()
        .gap_3()
        .pl_4()
        .pr_4()
        .min_h(px(52.0))
        .child(leading(glyph(icons::WB_SHIFT)))
        .child(
            text(name.clone())
                .flex_1()
                .text_size(px(crate::ui::ty::BODY)),
        )
        .child(
            text(signed(value, zero))
                .text_size(px(crate::ui::ty::BODY))
                .text_color(move || token("list-secondary")),
        )
        .child(
            view()
                .flex_row()
                .gap(px(6.0))
                .child(round_button(
                    "−",
                    format!("{name} −"),
                    value > 0,
                    move || less(value - 1),
                ))
                .child(round_button(
                    "+",
                    format!("{name} +"),
                    value < max,
                    move || more(value + 1),
                )),
        )
        .child((!last).then(separator))
        .into_element()
}
