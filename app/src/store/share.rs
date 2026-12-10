//! Share links (`domain::share`): sharing a recipe or an imported Look of the
//! camera through the system share sheet, and adding a share that the person
//! opened (a `grkit://` link of the site's share page, or a link that they
//! paste) to the camera. Also the original file of one photo of the card,
//! through the same sheet.

use std::rc::Rc;

use grkit_core::cover::Cover;
use grkit_core::recipes::{Built, Family, TextRecipe, parse_text};
use grkit_core::share::{Shared, SharedLook};
use nsh_core::prelude::*;
use nsh_extra::share::ShareRequest;

use super::alerts::HudTask;
use super::session::{SessionEvent, Surface};
use super::{Alert, AppState, LookAction, LookKey, Notice, RecipeAction, RecipeKey, Route, Tab};
use crate::domain::Look;
use crate::domain::looks::LookChange;
use crate::domain::recipes::{RecipeChange, RecipeError, family_of};
use crate::domain::share::{self as link, LinkRef, LookStep, Plan, ShareError};
use crate::platform::{self, ShareSheet};

/// The file that records that the person confirmed the rights to share an
/// imported Look, so the app asks once.
const RIGHTS_FILE: &str = "share-rights-confirmed";
/// The folder of the cache that holds the last original shared.
const SHARED_PHOTOS: &str = "shared-photos";

/// What is being shared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShareTarget {
    /// A recipe of the camera, by ID.
    Recipe(u32),
    /// A Look of the camera, by ID.
    Look(String),
    /// An item of the phone, by ID.
    PhoneItem(String),
    /// The original of a photo of the card, by its path (`folder/file`).
    Photo(String),
}

/// A recipe from copied text, while its page shows: the recipe of the text
/// and what it makes for a camera line. The open share holds the recipe.
#[derive(Clone, Debug, PartialEq)]
pub struct TextImport {
    pub text: TextRecipe,
    pub family: Family,
    pub built: Built,
}

/// Share state, kept in the app state (`Copy` handles).
#[derive(Clone, Copy)]
pub struct ShareStore {
    /// The share that the person opened.
    incoming: Signal<Option<Shared>>,
    /// The recipe text of the open share, when it comes from copied text.
    text: Signal<Option<TextImport>>,
    /// The recipes of a copied text that holds more than one, to choose from
    /// (`Route::RecipeText`).
    found: Signal<Vec<TextRecipe>>,
    /// What is being shared.
    sharing: Signal<Option<ShareTarget>>,
}

impl ShareStore {
    pub fn new() -> Self {
        Self {
            incoming: signal(None),
            text: signal(None),
            found: signal(Vec::new()),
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

    /// The share of `target` is being made.
    pub fn share_working(self, target: &ShareTarget) -> bool {
        self.share
            .sharing
            .with(|busy| busy.as_ref() == Some(target))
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
        self.share_flow(ShareTarget::Recipe(id), title, source, move |data| {
            link::recipe_payload(&item.recipe, look_id.as_deref(), data.as_ref())
        });
    }

    /// Share an imported Look of the camera.
    pub fn share_look(self, id: String) {
        let Some(look) = self.look(&id) else { return };
        let title = format!("{} · GRKit", look.name);
        self.share_flow(
            ShareTarget::Look(id),
            title,
            ShareLook::Camera(Box::new(look)),
            |data| match data {
                Some(data) => link::look_payload(&data),
                None => Err("no Look data".into()),
            },
        );
    }

    /// Share the original file of the photo at `path`: the camera sends it
    /// to the phone first, one photo at a time, under a modal that shows the
    /// progress and can stop it.
    pub fn share_photo(self, path: String) {
        if self.share.sharing.with(Option::is_some) {
            return;
        }
        self.share
            .sharing
            .set(Some(ShareTarget::Photo(path.clone())));
        self.run(async move {
            let result = self.read_photo_original(&path).await;
            self.share.sharing.set(None);
            let shared = match result {
                Ok(file) => nsh_extra::share::show(ShareRequest::new().file(file))
                    .await
                    .map(|_| ())
                    .map_err(|error| error.to_string()),
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => Ok(()),
                Err(error) => Err(error.to_string()),
            };
            if let Err(error) = shared {
                app_warn!("Sharing the original of {path} failed: {error}");
                self.alert(Alert::PhotoUnreadable);
            }
        });
    }

    /// The original of the photo at `path`, in a folder of the cache that
    /// holds only the last one: a share target may still read it.
    async fn read_photo_original(self, path: &str) -> std::io::Result<std::path::PathBuf> {
        let dir = nsh_core::cache_dir()
            .ok_or(std::io::ErrorKind::NotFound)?
            .join(SHARED_PHOTOS);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)?;
        let file = dir.join(path.rsplit('/').next().unwrap_or(path));
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let cancel = stop.clone();
        let hud = Rc::new(self.show_hud_cancellable(HudTask::ReadingPhoto, move || {
            cancel.store(true, std::sync::atomic::Ordering::Relaxed)
        }));
        let progress = Rc::new(move |share: f32| hud.progress(share));
        self.api()
            .photo_original(path, file.clone(), progress, stop)
            .await
            .map(|()| file)
    }

    pub(super) fn share_flow(
        self,
        target: ShareTarget,
        title: String,
        look: ShareLook,
        payload: impl FnOnce(Option<SharedLook>) -> Result<Vec<u8>, String> + 'static,
    ) {
        if self.share.sharing.with(Option::is_some) {
            return;
        }
        self.share.sharing.set(Some(target));
        self.run(async move {
            let result = async {
                if !matches!(look, ShareLook::None) && !self.confirm_share_rights().await {
                    return Ok(None);
                }
                // Reading the Look from the camera and making the link take
                // a while: a modal holds the app, as GR Snap's.
                let _hud = self.show_hud(HudTask::PreparingShare);
                let data = match &look {
                    ShareLook::Camera(look) => Some(self.shared_look_data(look).await?),
                    ShareLook::Phone(data) => Some(data.clone()),
                    ShareLook::None => None,
                };
                let payload = payload(data).map_err(ShareError::Service)?;
                self.api().create_share(payload).await.map(Some)
            }
            .await;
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
                        // The phones do not say whether the clipboard took
                        // it: only a refusal goes without the notice.
                        if set_clipboard_text(url).await != ClipboardWrite::Failed {
                            self.notify(Notice::LinkCopied);
                        }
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
            .map_err(|_| ShareError::LookUnreadable)?;
        let cover = look.cover.clone().unwrap_or_else(|| look.shown_cover());
        Ok(SharedLook { grf, cover })
    }

    /// Ask once whether the person has the right to share an imported Look.
    async fn confirm_share_rights(self) -> bool {
        let file = data_dir().map(|dir| dir.join(RIGHTS_FILE));
        if file.as_ref().is_some_and(|f| f.exists()) {
            return true;
        }
        let confirmed = self.ask(Alert::ShareRights).await;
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
                    let _hud = self.show_hud(HudTask::OpeningShare);
                    self.api().resolve_share(&code).await
                }
            };
            match payload.and_then(|text| link::decode_text(&text)) {
                Ok(shared) => {
                    self.share.text.set(None);
                    self.open_share(shared);
                }
                Err(error) => self.alert(Alert::Share(error)),
            }
        });
    }

    /// Open each `grkit://` link that opens the app (the site's share pages).
    pub(super) fn watch_share_links(self) {
        self.spawn_task(async move {
            loop {
                let url = next_url_scheme_open().await;
                self.receive_share(url);
            }
        });
    }

    /// Open the share of a link on the clipboard (Add from Link).
    pub fn paste_share(self) {
        self.run(async move {
            match clipboard_text().await {
                text if link::find_link(&text).is_some() => self.receive_share(text),
                _ => self.alert(Alert::Share(ShareError::NoLink)),
            }
        });
    }

    /// Add from Clipboard of the recipes: a share link, else the recipes of
    /// copied text. One recipe opens its page; more open a list to choose
    /// from.
    pub fn paste_recipe(self) {
        self.run(async move {
            let text = clipboard_text().await;
            self.add_recipe_text(text);
        });
    }

    /// Add from Clipboard of `text`, the text on the clipboard.
    pub fn add_recipe_text(self, text: String) {
        if link::find_link(&text).is_some() {
            self.receive_share(text);
            return;
        }
        let mut found = parse_text(&text);
        match found.len() {
            0 => self.alert(Alert::Share(ShareError::NoRecipe)),
            1 => self.open_text(found.remove(0)),
            _ => {
                self.share.found.set(found);
                self.push(Route::RecipeText);
            }
        }
    }

    /// The recipes of the copied text, to choose from.
    pub fn text_found(self) -> Vec<TextRecipe> {
        self.share.found.get()
    }

    /// The camera line that a recipe text is made for: the connected
    /// camera's, else the last camera's.
    pub fn text_family(self) -> Option<Family> {
        self.recipe_family()
            .or_else(|| self.remembered().map(|camera| family_of(camera.model)))
    }

    /// The recipe of the open share, when it comes from copied text.
    pub fn text_import(self) -> Option<TextImport> {
        self.share.text.get()
    }

    /// Open the page of a recipe of copied text, made for the camera line.
    pub fn open_text(self, text: TextRecipe) {
        let Some(family) = self.text_family() else {
            self.alert(Alert::Share(ShareError::TextNoCamera));
            return;
        };
        let Ok(built) = text.build(family) else {
            self.alert(Alert::Share(ShareError::TextNotOnCamera));
            return;
        };
        let shared = text_share(&built);
        self.share.text.set(Some(TextImport {
            text,
            family,
            built,
        }));
        self.open_share(shared);
    }

    fn open_share(self, shared: Shared) {
        let tab = share_tab(&shared);
        self.close_share_page();
        self.share.incoming.set(Some(shared));
        self.shown(Surface::Share);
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

    /// The session's part in an open share: a camera that connects reads
    /// what adding it takes (the recipes read with the session), and shows
    /// its page again on the tab of its kind.
    pub(super) fn share_on(self, event: SessionEvent) {
        if event != SessionEvent::Started {
            return;
        }
        let Some(mut shared) = self.incoming_share() else {
            return;
        };
        // A recipe text is made again for the line of the camera that
        // connected. A line without its type keeps the recipe of the other
        // line, which the page says the camera cannot take.
        if let Some(import) = self.text_import()
            && let Some(family) = self.recipe_family()
            && family != import.family
            && let Ok(built) = import.text.build(family)
        {
            shared = text_share(&built);
            self.share.incoming.set(Some(shared.clone()));
            self.share.text.set(Some(TextImport {
                family,
                built,
                ..import
            }));
        }
        self.load_catalog();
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
        self.add_shared(shared, RecipeKey::Share, |app| {
            app.share.incoming.set(None);
            app.share.text.set(None);
            app.close_share_page();
        });
    }

    /// Add `shared` to the connected camera, its Look first, then the recipe,
    /// as the work `key` (`recipe_working(key, RecipeAction::Add)`); `done`
    /// runs once it is added.
    pub(crate) fn add_shared(
        self,
        shared: Shared,
        key: RecipeKey,
        done: impl FnOnce(AppState) + 'static,
    ) {
        let Some(Plan::Add { recipe, look }) = self.plan_for(&shared) else {
            return;
        };
        let work = (key, RecipeAction::Add);
        if !self.claim_recipe(&work) {
            return;
        }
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
            let looked = async {
                match look {
                    LookStep::Put { look, id } => {
                        let change = LookChange::Content {
                            id: id.clone(),
                            grf: look.grf,
                            cover: Some(look.cover),
                        };
                        self.look_change_for(LookKey::Look(id), LookAction::Add, change)
                            .await
                    }
                    LookStep::Catalog(id) => self.ensure_official_look(&id).await,
                    LookStep::None | LookStep::Stored(_) | LookStep::Unlock(_) => Ok(()),
                }
            };
            // The session's end reset the slot, and said so; a newer session
            // may hold an equal claim.
            let Some(looked) = self.within_session(looked).await else {
                return;
            };
            if let Err(error) = looked {
                self.release_recipe(&work);
                self.change_failed(Alert::Recipe(RecipeError::Look(error)));
                return;
            }
            let added = Notice::ShareAdded { name, restart };
            match recipe {
                Some(recipe) => {
                    let change = RecipeChange::AddRecipe(recipe);
                    if self.send_recipe_change(work, change).await {
                        self.notify(added);
                        done(self);
                    }
                }
                None => {
                    self.release_recipe(&work);
                    self.notify(added);
                    done(self);
                }
            }
        });
    }

    /// The page of an open share closed.
    pub fn close_share(self) {
        self.share.incoming.set(None);
        self.share.text.set(None);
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

/// The share of the recipe that a text makes: no Film Look of GRKit.
fn text_share(built: &Built) -> Shared {
    Shared::Recipe {
        recipe: built.recipe.clone(),
        look_id: None,
        look: None,
    }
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
