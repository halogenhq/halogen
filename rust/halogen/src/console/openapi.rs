use laravel::console::{Console, command};
use laravel::prelude::*;

use crate::panel::Panels;

/// Write the OpenAPI 3.1 document of a panel's HTTP API, as `GET {panel}/api/openapi.json` answers
/// it, for a client generator or a CI check of what the API serves: to standard output, or to a
/// file. The panel is the only one with an API unless `--panel` names one.
#[command("halogen:openapi")]
pub(super) async fn openapi(
    /// The ID of the panel whose API to describe, such as `admin`.
    #[arg(long)]
    panel: Option<String>,
    /// The file to write the document to, rather than standard output.
    #[arg(long)]
    output: Option<String>,
    panels: Inject<Panels>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let documents = panels.openapi();
    let chosen: Vec<_> = documents
        .iter()
        .filter(|(id, _)| panel.as_deref().is_none_or(|panel| panel == *id))
        .collect();
    let document = match chosen.as_slice() {
        [(_, document)] => document()?,
        [] => {
            console.error(match &panel {
                Some(panel) => format!("No panel `{panel}` serves an API: add `.api(Api::new())` to it."),
                None => "No panel serves an API: add `.api(Api::new())` to one.".to_owned(),
            });
            return Ok(1);
        }
        _ => {
            let ids: Vec<&str> = chosen.iter().map(|(id, _)| *id).collect();
            console.error(format!(
                "The panels {} serve an API: name one with `--panel`.",
                ids.join(", ")
            ));
            return Ok(1);
        }
    };
    match output {
        Some(path) => {
            std::fs::write(&path, format!("{document}\n"))?;
            console.success(format!("Wrote the OpenAPI document to `{path}`."));
        }
        None => console.line(document),
    }
    Ok(0)
}
