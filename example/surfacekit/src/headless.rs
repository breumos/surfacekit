//! Content for a frontend in another process: a JSON API, TypeScript types, and preview tokens.

use std::fmt::Write as _;
use std::path::PathBuf;

use laravel::console::{Console, command};
use laravel::crypt;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Surface;
use crate::schema::{Control, Field};
use crate::store::{Entry, Stage, is_slug};

/// Lets a frontend read drafts for a while. The admin puts one in the preview frame's URL.
#[derive(Serialize, Deserialize)]
struct Preview {
    expires: i64,
}

/// A token for a query string. It's Base64, whose `+` would read back as a space.
pub(crate) fn preview_token() -> laravel::Result<String> {
    let token = crypt::encrypt(Preview { expires: laravel::now().timestamp().as_second() + 3600 })?;

    Ok(token.replace('+', "%2B"))
}

/// Published content for everyone, and drafts for a request with a preview token.
fn stage(request: &Request) -> laravel::Result<Stage> {
    let Some(token) = request.header("x-surface-preview") else { return Ok(Stage::Published) };

    match crypt::decrypt::<Preview>(token) {
        Ok(preview) if preview.expires > laravel::now().timestamp().as_second() => Ok(Stage::Draft),
        _ => Err(laravel::abort_with(403, "the preview has expired; reopen it from the admin")),
    }
}

fn body(entry: Entry) -> Value {
    json!({ "slug": entry.slug, "data": entry.data })
}

/// `GET /api/content/{collection}`
pub async fn index(
    surface: Inject<Surface>,
    Params(collection): Params<String>,
    request: Request,
) -> laravel::Result<Json<Vec<Value>>> {
    surface.registry.find_collection(&collection).or_abort(404)?;
    let entries = surface.store.list(&collection, stage(&request)?).await?;

    Ok(Json(entries.into_iter().map(body).collect()))
}

/// `GET /api/content/{collection}/{slug}`
pub async fn show(
    surface: Inject<Surface>,
    Params((collection, slug)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Json<Value>> {
    if !is_slug(&slug) || surface.registry.find_collection(&collection).is_none() {
        return Err(laravel::abort(404));
    }

    let entry = surface.store.find(&collection, &slug, stage(&request)?).await?.or_abort(404)?;
    Ok(Json(body(entry)))
}

/// Write TypeScript types for every component and collection.
#[command("surface:types")]
pub async fn types(
    /// The file to write.
    out: PathBuf,
    console: &mut Console,
    surface: Inject<Surface>,
) -> laravel::Result<()> {
    tokio::fs::write(&out, surface.typescript()).await?;

    console.success(format!("Wrote {}.", out.display()));
    Ok(())
}

fn object(fields: &[Field]) -> String {
    let mut object = "{".to_owned();
    for field in fields {
        let ty = match &field.control {
            Control::Text | Control::Prose | Control::Link => "string".to_owned(),
            Control::Toggle => "boolean".to_owned(),
            Control::Number => "number".to_owned(),
            Control::Select { options } => {
                options.iter().map(|option| format!("{option:?}")).collect::<Vec<_>>().join(" | ")
            }
            Control::Blocks => "Block[]".to_owned(),
        };
        let _ = write!(object, " {}: {ty};", field.name);
    }
    object + " }"
}

impl Surface {
    pub fn typescript(&self) -> String {
        let mut types = "// Written by `surface:types`. Don't edit.\n\nexport interface Components {\n".to_owned();
        for component in &self.registry.components {
            let _ = writeln!(types, "  {}: {};", component.kind, object(&(component.schema.fields)()));
        }
        types += "}\n\nexport interface Collections {\n";
        for collection in &self.registry.collections {
            let _ = writeln!(types, "  {}: {};", collection.slug, object(&(collection.schema.fields)()));
        }
        types += "}\n\nexport type Block = {\n  [K in keyof Components]: { id: string; kind: K; settings: Components[K] };\n}[keyof Components];\n";
        types
    }
}
