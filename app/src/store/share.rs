//! Share links (`domain::share`): sharing a recipe or an imported Look of the
//! camera through the system share sheet, and adding a share that the person
//! opened (a `grkit://` link of the site's share page, or a link that they
//! paste) to the camera.

use grkit_core::cover::Cover;
use grkit_core::share::{Shared, SharedLook};
use nsh_base::alert_dialog;
use nsh_core::prelude::*;

use super::{Alert, AppState, RecipeAction, Route, Tab};
use crate::domain::Look;
use crate::domain::looks::LookChange;
use crate::domain::recipes::{RecipeChange, RecipeError};
use crate::domain::share::{self as link, LinkRef, LookStep, Plan, ShareError};
use crate::platform::{self, ShareSheet};
use crate::strings::tr;

/// The file that records that the person confirmed the rights to share an
/// imported Look, so the app asks once.
const RIGHTS_FILE: &str = "share-rights-confirmed";

/// Share state, kept in the app state (`Copy` handles).
#[derive(Clone, Copy)]
pub struct ShareStore {
    /// The share that the person opened.
    incoming: Signal<Option<Shared>>,
    /// The key of the recipe (`recipe:<id>`) or Look (`look:<id>`) that is
    /// being shared.
    sharing: Signal<Option<String>>,
}

impl ShareStore {
    pub fn new() -> Self {
        Self {
            incoming: signal(None),
            sharing: signal(None),
        }
    }
}

impl Default for ShareStore {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    /// The share that the person opened, while its page shows.
    pub fn incoming_share(self) -> Option<Shared> {
        self.share.incoming.get()
    }

    /// The share of `key` is being made.
    pub fn share_working(self, key: &str) -> bool {
        self.share.sharing.with(|busy| busy.as_deref() == Some(key))
    }

    /// Share a recipe of the camera, with the data of its Look when the Look
    /// is imported.
    pub fn share_recipe(self, id: u32) {
        let Some(item) = self.recipe(id) else { return };
        let look_id = link::recipe_look_id(&item.recipe, item.effect_id.as_deref());
        let look = look_id.as_deref().and_then(|id| self.look(id));
        let title = format!("{} · GRKit", self.recipe_name(&item));
        let imported = look_id.as_deref().is_some_and(link::is_imported);
        let source = match look {
            Some(look) if imported => ShareLook::Camera(Box::new(look)),
            _ => ShareLook::None,
        };
        self.share_flow(format!("recipe:{id}"), title, source, move |data| {
            link::recipe_payload(&item.recipe, look_id.as_deref(), data.as_ref())
        });
    }

    /// Share an imported Look of the camera.
    pub fn share_look(self, id: String) {
        let Some(look) = self.look(&id) else { return };
        let title = format!("{} · GRKit", look.name);
        self.share_flow(
            format!("look:{id}"),
            title,
            ShareLook::Camera(Box::new(look)),
            |data| match data {
                Some(data) => link::look_payload(&data),
                None => Err("no Look data".into()),
            },
        );
    }

    pub(super) fn share_flow(
        self,
        key: String,
        title: String,
        look: ShareLook,
        payload: impl FnOnce(Option<SharedLook>) -> Result<Vec<u8>, String> + 'static,
    ) {
        if self.share.sharing.with(Option::is_some) {
            return;
        }
        self.share.sharing.set(Some(key));
        self.run(async move {
            let result = async {
                if !matches!(look, ShareLook::None) && !self.confirm_share_rights().await {
                    return Ok(None);
                }
                // Reading the Look from the camera and making the link take
                // a while: a modal holds the app, as GR Snap's.
                self.show_hud(tr("share.preparing", &[]));
                let data = match &look {
                    ShareLook::Camera(look) => Some(self.shared_look_data(look).await?),
                    ShareLook::Phone(data) => Some(data.clone()),
                    ShareLook::None => None,
                };
                let payload = payload(data).map_err(ShareError::Service)?;
                self.api().create_share(payload).await.map(Some)
            }
            .await;
            self.hide_hud();
            self.share.sharing.set(None);
            match result {
                Ok(Some(url)) => {
                    let image = match &look {
                        ShareLook::Camera(look) => cover_png(&look.shown_cover()),
                        ShareLook::Phone(data) => cover_png(&data.cover),
                        ShareLook::None => None,
                    };
                    let sheet = ShareSheet {
                        url: url.clone(),
                        title,
                        image,
                    };
                    if !platform::share_sheet(sheet).await {
                        set_clipboard(url);
                        self.show_toast(tr("share.copied", &[]));
                    }
                }
                Ok(None) => {}
                Err(error) => self.alert(Alert::Share(error)),
            }
        });
    }

    /// The GRF of an imported Look of the camera, with the cover that draws
    /// its icon.
    pub(super) async fn shared_look_data(self, look: &Look) -> Result<SharedLook, ShareError> {
        let grf = self
            .api()
            .look_content(&look.id, &look.content_hash)
            .await
            .map_err(|_| ShareError::Service(tr("share.error.look_unreadable", &[])))?;
        let cover = look.cover.clone().unwrap_or_else(|| look.shown_cover());
        Ok(SharedLook { grf, cover })
    }

    /// Ask once whether the person has the right to share an imported Look.
    async fn confirm_share_rights(self) -> bool {
        let file = data_dir().map(|dir| dir.join(RIGHTS_FILE));
        if file.as_ref().is_some_and(|f| f.exists()) {
            return true;
        }
        let answer = alert_dialog()
            .title(tr("share.rights_title", &[]))
            .description(tr("share.rights_body", &[]))
            .cancel("cancel", tr("looks.cancel", &[]))
            .action("share", tr("share.rights_confirm", &[]))
            .show()
            .await;
        let confirmed = matches!(answer, Ok(a) if a.action.as_deref() == Some("share"));
        if confirmed && let Some(file) = file {
            let _ = std::fs::write(file, b"1");
        }
        confirmed
    }

    /// Open a share from `text`: a `grkit://` link, a short link, or a
    /// message that holds one.
    pub fn receive_share(self, text: String) {
        let Some(found) = link::find_link(&text) else {
            self.alert(Alert::Share(ShareError::Unreadable));
            return;
        };
        self.run(async move {
            let payload = match found {
                LinkRef::Payload(text) => Ok(text),
                LinkRef::Short(code) => {
                    // The share service answers the short link.
                    self.show_hud(tr("share.opening", &[]));
                    let text = self.api().resolve_share(&code).await;
                    self.hide_hud();
                    text
                }
            };
            match payload.and_then(|text| link::decode_text(&text)) {
                Ok(shared) => self.open_share(shared),
                Err(error) => self.alert(Alert::Share(error)),
            }
        });
    }

    /// Open each `grkit://` link that opens the app (the site's share pages).
    pub(super) fn watch_share_links(self) {
        self.root.run(|| {
            spawn(async move {
                loop {
                    let url = next_url_scheme_open().await;
                    self.receive_share(url);
                }
            });
        });
    }

    /// Open the share of a link on the clipboard (Add from Link).
    pub fn paste_share(self) {
        self.run(async move {
            match clipboard_string().await {
                text if link::find_link(&text).is_some() => self.receive_share(text),
                _ => self.alert(Alert::Share(ShareError::NoLink)),
            }
        });
    }

    fn open_share(self, shared: Shared) {
        let tab = share_tab(&shared);
        self.close_share_page();
        self.share.incoming.set(Some(shared));
        self.refresh_looks();
        self.refresh_recipes();
        self.load_catalog();
        // Without a camera this is the Camera tab.
        self.set_tab(tab);
        self.push(Route::SharedLink);
    }

    /// Connect Camera on the page of a share: the page makes way for the
    /// Camera tab, and the share stays open until a camera connects.
    pub fn connect_for_share(self) {
        self.close_share_page();
        self.set_tab(Tab::Camera);
    }

    /// A camera connected while a share is open: read what adding it takes,
    /// and show its page again on the tab of its kind.
    pub(super) fn share_camera_connected(self) {
        let Some(shared) = self.incoming_share() else {
            return;
        };
        self.load_catalog();
        self.refresh_recipes();
        if !self.share_page_shown() {
            self.set_tab(share_tab(&shared));
            self.push(Route::SharedLink);
        }
    }

    fn share_page_shown(self) -> bool {
        self.stacks.with(|stacks| {
            stacks
                .iter()
                .any(|stack| stack.contains(&Route::SharedLink))
        })
    }

    /// What adding the open share takes on the connected camera, or `None`
    /// while the camera, its Looks, or its recipes are not read.
    pub fn share_plan(self) -> Option<Plan> {
        self.plan_for(&self.incoming_share()?)
    }

    /// What adding `shared` (a share, or an item of the phone) takes on the
    /// connected camera, or `None` while it is not read.
    pub fn plan_for(self, shared: &Shared) -> Option<Plan> {
        let family = self.recipe_family()?;
        let looks = self.looks_snapshot()?;
        let recipes = self.recipes_snapshot()?;
        let names = recipes.clone();
        Some(link::plan(shared, family, &looks, &recipes, |id| {
            names
                .recipes
                .iter()
                .find(|r| r.id == id)
                .map(|item| self.recipe_name(item))
                .unwrap_or_default()
        }))
    }

    /// Add the open share: its Look first, then the recipe.
    pub fn add_share(self) {
        let Some(shared) = self.incoming_share() else {
            return;
        };
        self.add_shared(shared, "share", |app| {
            app.share.incoming.set(None);
            app.close_share_page();
        });
    }

    /// Add `shared` to the connected camera, its Look first, then the recipe,
    /// as the work `key` (`recipe_working(key, RecipeAction::Add)`); `done`
    /// runs once it is added.
    pub(crate) fn add_shared(
        self,
        shared: Shared,
        key: &str,
        done: impl FnOnce(AppState) + 'static,
    ) {
        let Some(Plan::Add { recipe, look }) = self.plan_for(&shared) else {
            return;
        };
        if !self.claim_recipe(key, RecipeAction::Add) {
            return;
        }
        let work = (key.to_owned(), RecipeAction::Add);
        self.run(async move {
            let restart = !matches!(
                look,
                LookStep::None | LookStep::Stored(_) | LookStep::Unlock(_)
            );
            let name = match (&recipe, &look) {
                (Some(recipe), _) => recipe.name.clone(),
                (None, LookStep::Put { look, .. }) => look.id().unwrap_or_default(),
                _ => String::new(),
            };
            let looked = match look {
                LookStep::Put { look, id } => {
                    let boot = self.looks_snapshot().map(|s| s.boot_id).unwrap_or_default();
                    let change = LookChange::Content {
                        id,
                        grf: look.grf,
                        cover: Some(look.cover),
                    };
                    let answer = self.api().change_look(&boot, change).await;
                    self.refresh_looks();
                    answer
                }
                LookStep::Catalog(id) => self.ensure_official_look(&id).await,
                LookStep::None | LookStep::Stored(_) | LookStep::Unlock(_) => Ok(()),
            };
            if let Err(error) = looked {
                self.release_recipe(&work);
                self.alert_recipe_error(RecipeError::Look(error));
                return;
            }
            let toast = if restart {
                tr("share.added_restart", &[("name", &name)])
            } else {
                tr("share.added", &[("name", &name)])
            };
            match recipe {
                Some(recipe) => self.run_recipe_change(
                    work,
                    RecipeChange::AddRecipe(recipe),
                    move |app| {
                        app.show_toast(toast);
                        done(app);
                    },
                    |_| {},
                ),
                None => {
                    self.release_recipe(&work);
                    self.show_toast(toast);
                    done(self);
                }
            }
        });
    }

    /// The page of an open share closed.
    pub fn close_share(self) {
        self.share.incoming.set(None);
    }

    /// Leave the page of the share after it was added.
    fn close_share_page(self) {
        self.stacks.update(|stacks| {
            for stack in stacks.iter_mut() {
                if let Some(at) = stack.iter().position(|route| *route == Route::SharedLink) {
                    stack.truncate(at);
                }
            }
        });
    }
}

/// The imported Look of a share, which travels as data: none, a Look of the
/// camera (read from it), or one that the phone keeps.
pub(super) enum ShareLook {
    None,
    Camera(Box<Look>),
    Phone(SharedLook),
}

/// The tab whose page lists what the share adds.
fn share_tab(shared: &Shared) -> Tab {
    match shared {
        Shared::Recipe { .. } => Tab::Recipes,
        Shared::Look(_) => Tab::Looks,
    }
}

/// The PNG of a cover, for the preview of the share sheet.
fn cover_png(cover: &Cover) -> Option<Vec<u8>> {
    let pixels = cover.pixels().ok()?;
    grkit_core::png::encode_rgba8(40, 40, &pixels).ok()
}
