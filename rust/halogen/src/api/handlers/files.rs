use laravel::http::header;
use laravel::prelude::*;
use laravel::storage::InvalidPath;

use super::show::CACHE_CONTROL;
use super::{Call, Place, RouteParams};
use crate::PanelUser;
use crate::ai::Operation;
use crate::panel::AnyPanel;
use crate::records::HeldFile;

// The framework streams the file, with its ranges, in a sandbox and never sniffed.
pub(crate) async fn show<U: PanelUser>(
    panel: &AnyPanel<U>,
    place: &Place,
    params: RouteParams,
    request: Request,
) -> laravel::Result<Response> {
    let call = Call::new(panel, &request, place, &params, Operation::Read).await?;
    let file = params.file.as_deref().ok_or_else(|| laravel::abort(404))?;
    let HeldFile { storage, path, name } = call.records().file(params.key()?, file).await?;
    let disk = storage.disk()?;
    let is_stored = match disk.exists(&path).await {
        Err(error) if error.is::<InvalidPath>() => false,
        is_stored => is_stored?,
    };
    if !is_stored {
        return Err(laravel::abort(404));
    }
    let mut download = disk.download(&path)?;
    if let Some(name) = name {
        download = download.name(name);
    }
    Ok(download
        .into_response()
        .with_header(header::CACHE_CONTROL, CACHE_CONTROL))
}
