use std::borrow::Cow;
use std::path::Path;

use laravel::embed::Embedded;
use laravel::http::header;
use laravel::prelude::*;

/// The panel's bundle, which the panel registers as the `halogen` package assets too, so that
/// `vendor_asset` gives each file its `?id=` hash.
pub(crate) const ASSETS: Embedded = laravel::embed!("dist");

/// The directory that [`ASSETS`] embeds. With `APP_DEBUG` on, its files are read from there while
/// it exists, as `embed!` reads them, so that `npm run watch` needs no Rust rebuild.
const DIST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/dist");

/// A file of the panel's bundle, `GET /vendor/halogen/{*path}`, in place of the framework's route
/// for the `halogen` assets, which sends a file `immutable` only at the `?id=` that `vendor_asset`
/// gives it (upstream ask U27). Vite names every file in `assets/` by its content hash, and the
/// chunks import each other by those names, so they are immutable at any URL. The entry, the
/// stylesheet and the runtime modules keep their names, and are immutable at their `?id=` only.
pub async fn show(Params(path): Params<String>, request: Request) -> laravel::Result<Response> {
    let contents = read(&path).ok_or_else(|| laravel::abort(404))?;
    let versioned = path.starts_with("assets/") || {
        let url = laravel::url::vendor_asset("halogen", &path);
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

/// The bundle's file at `path`, if `path` is a plain path to one.
fn read(path: &str) -> Option<Cow<'static, [u8]>> {
    let plain = path
        .split('/')
        .all(|part| !part.is_empty() && !part.starts_with('.') && !part.contains(['\\', ':']));
    if !plain {
        return None;
    }
    if laravel::config().app.debug && Path::new(DIST).is_dir() {
        return std::fs::read(Path::new(DIST).join(path)).ok().map(Cow::Owned);
    }
    ASSETS.get(path).map(Cow::Borrowed)
}
