use std::borrow::Cow;

use laravel::http::header;
use laravel::prelude::*;

use crate::Renderer;
use crate::renderer::{bundle_file, namespace};

/// A file of the renderer `R`'s bundle, `GET /vendor/halogen-{id}/{*path}`, in place of the
/// framework's route for its package assets, which sends a file `immutable` only at the `?id=` that
/// `vendor_asset` gives it (upstream ask U27). Vite names every file in `assets/` by its content
/// hash, and the chunks import each other by those names, so they are immutable at any URL. The
/// entry, the stylesheets and the shared modules' entries keep their names, and are immutable at
/// their `?id=` only.
pub(crate) async fn show<R: Renderer>(Params(path): Params<String>, request: Request) -> laravel::Result<Response> {
    let contents = bundle_file::<R>(&path).ok_or_else(|| laravel::abort(404))?;
    let versioned = path.starts_with("assets/") || {
        let url = laravel::url::vendor_asset(&namespace(R::ID), &path);
        let id = url.split_once('?').map_or("", |(_, id)| id);
        request
            .uri()
            .query()
            .is_some_and(|query| query.split('&').any(|pair| pair == id))
    };
    let content_type = mime_guess::from_path(&path).first_or_octet_stream();
    let cache_control = match versioned {
        true => "public, max-age=31536000, immutable",
        false => "no-cache",
    };
    let headers = [
        (header::CONTENT_TYPE, content_type.as_ref()),
        (header::CACHE_CONTROL, cache_control),
    ];
    Ok(match contents {
        Cow::Borrowed(contents) => (headers, contents).into_response(),
        Cow::Owned(contents) => (headers, contents).into_response(),
    })
}
