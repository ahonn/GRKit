//! Camera recipes over HTTP (`/v1/recipes`). Each change applies at once and
//! answers with the list as it is after the change. A change names the
//! camera start that the phone read the recipes in (`X-GRKit-Boot-Id`).

use std::time::Duration;

use grkit_protocol::routes;
use nsh_core::element::HttpResponse;
use serde_json::json;

use super::{Fetched, client::ServiceClient};
use crate::domain::{
    recipes::{RecipeChange, RecipeError, RecipesSnapshot, parse_recipes},
    service::ServiceError,
};

const CLIENT: ServiceClient = ServiceClient::new(Duration::from_secs(15));

fn snapshot(response: HttpResponse) -> Result<Fetched<RecipesSnapshot>, RecipeError> {
    let value = parse_recipes(&response.body)
        .map_err(|error| RecipeError::Service(ServiceError::Decode(error)))?;
    Ok(Fetched {
        value,
        body: response.body,
    })
}

/// The recipes of the camera, with the answer they were read from.
pub async fn list() -> Result<Fetched<RecipesSnapshot>, RecipeError> {
    snapshot(CLIENT.get(routes::RECIPES).await?)
}

/// One change; the answer is the list after it.
pub async fn change(boot_id: &str, change: RecipeChange) -> Result<RecipesSnapshot, RecipeError> {
    let (method, path, body) = match change {
        RecipeChange::Enabled(id, on) => {
            ("PATCH", routes::recipe(id), Some(json!({"enabled": on})))
        }
        RecipeChange::Rename(id, name) => {
            ("PATCH", routes::recipe(id), Some(json!({"name": name})))
        }
        RecipeChange::Delete(id) => ("DELETE", routes::recipe(id), None),
        RecipeChange::Order(ids) => (
            "PUT",
            routes::RECIPES_ORDER.to_owned(),
            Some(json!({"ids": ids})),
        ),
        RecipeChange::Apply(id) => ("POST", routes::recipe_apply(id), None),
        RecipeChange::Undo => ("POST", routes::RECIPES_UNDO.to_owned(), None),
        RecipeChange::Add(preset) => (
            "POST",
            routes::RECIPES.to_owned(),
            Some(json!({"preset": preset})),
        ),
        RecipeChange::AddRecipe(recipe) => (
            "POST",
            routes::RECIPES.to_owned(),
            Some(json!({"recipe": recipe})),
        ),
    };
    let response = CLIENT
        .send_json(method, &path, body.as_ref(), Some(boot_id))
        .await?;
    Ok(snapshot(response)?.value)
}
