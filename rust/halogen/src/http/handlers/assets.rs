use laravel::http::{HeaderMap, header};
use laravel::prelude::*;
use mime_guess::mime;

use crate::api::etag::none_match_fails;
use crate::public_file::PublicFile;
use crate::renderer::{bundle_file, namespace};
use crate::tenancy::Segments;
use crate::{Panel, PanelId, PanelUser, Renderer};

struct File<'a> {
    path: &'a str,
    hash: &'a str,
    is_named_by_content: bool,
}

// Vite names every file in `assets/` by its content hash, and the chunks import each other by those names, so they are
// immutable at any URL.
//
// A client that accepts Brotli gets the copy that the build compressed, `app.js.br` beside `app.js`.
pub(crate) async fn show<R: Renderer>(Params(path): Params<String>, request: Request) -> laravel::Result<Response> {
    // Another server may have the file while a release goes out, or this one once it's up to date.
    let plain =
        bundle_file::<R>(&path).ok_or_else(|| laravel::abort(404).with_header(header::CACHE_CONTROL, "no-store"))?;
    let url = laravel::url::vendor_asset(&namespace(R::ID), &path);
    let file = File {
        path: &path,
        hash: url.split_once("?id=").map_or("", |(_, hash)| hash),
        is_named_by_content: path.starts_with("assets/"),
    };
    Ok(respond(&request, &file, plain, || {
        bundle_file::<R>(&format!("{path}.br"))
    }))
}

// With `APP_DEBUG` the file is read for each request, so only the route's middleware compresses it.
pub(crate) async fn public(file: PublicFile, request: Request) -> laravel::Result<Response> {
    let contents = file.contents().ok_or_else(|| laravel::abort(404))?;
    let served = File {
        path: file.url(),
        hash: &contents.hash,
        is_named_by_content: file.is_named_by_content(),
    };
    Ok(respond(&request, &served, contents.plain.clone(), || {
        (!laravel::config().app.debug).then(|| contents.brotli()).flatten()
    }))
}

// The messages of a locale, at the URL of `AnyPanel::catalog_url`, which names their hash. A tab that an older deploy
// opened asks for a hash that this one doesn't have: it gets the messages of this one, which the browser doesn't keep
// for good under the other's URL.
pub(crate) async fn catalog<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Params(Segments(file)): Params<Segments<String>>,
    request: Request,
) -> laravel::Result<Response> {
    let module = file
        .strip_suffix(".js")
        .and_then(|locale| panel.localization.translator.module(locale))
        .ok_or_else(|| laravel::abort(404))?;
    let served = File {
        path: &file,
        hash: &module.hash,
        is_named_by_content: false,
    };
    Ok(respond(&request, &served, module.plain.clone(), || module.brotli()))
}

// The plain file goes to a client that doesn't accept Brotli, as does each file that has no Brotli copy, and the
// route's middleware compresses it.
fn respond<B: IntoResponse>(
    request: &Request,
    file: &File<'_>,
    plain: B,
    brotli: impl FnOnce() -> Option<B>,
) -> Response {
    let versioned = file.is_named_by_content
        || request
            .uri()
            .query()
            .is_some_and(|query| query.split('&').any(|pair| pair.strip_prefix("id=") == Some(file.hash)));
    let cache_control = if versioned {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    // Weak, since the compressed body and the plain one are the same file.
    let etag = format!("W/\"{}\"", file.hash);
    let headers = [
        (header::CACHE_CONTROL, cache_control),
        (header::ETAG, etag.as_str()),
        (header::VARY, "Accept-Encoding"),
    ];
    if request
        .header(header::IF_NONE_MATCH)
        .is_some_and(|asked| none_match_fails(asked, file.hash))
    {
        return (StatusCode::NOT_MODIFIED, headers).into_response();
    }
    let content_type = [(header::CONTENT_TYPE, content_type(file.path))];
    match accepts_brotli(request.headers()).then(brotli).flatten() {
        Some(brotli) => (headers, content_type, brotli)
            .into_response()
            .with_header(header::CONTENT_ENCODING, "br"),
        None => (headers, content_type, plain).into_response(),
    }
}

// A weight of zero refuses the coding (RFC 9110, section 12.4.2).
fn accepts_brotli(headers: &HeaderMap) -> bool {
    headers
        .get_all(header::ACCEPT_ENCODING)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .any(|coding| {
            let (name, weight) = coding.split_once(';').unwrap_or((coding, "q=1"));
            name.trim().eq_ignore_ascii_case("br")
                && weight
                    .trim()
                    .split_once('=')
                    .and_then(|(_, weight)| weight.trim().parse::<f32>().ok())
                    .is_some_and(|weight| weight > 0.0)
        })
}

fn content_type(path: &str) -> String {
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    if mime.type_() == mime::TEXT {
        format!("{mime}; charset=utf-8")
    } else {
        mime.to_string()
    }
}

#[cfg(test)]
mod tests {
    use laravel::http::HeaderValue;

    use super::*;

    fn accepts(value: &'static str) -> bool {
        accepts_brotli(&HeaderMap::from_iter([(
            header::ACCEPT_ENCODING,
            HeaderValue::from_static(value),
        )]))
    }

    #[test]
    fn a_client_accepts_brotli_by_its_name_at_a_weight_above_zero() {
        for value in ["br", "gzip, deflate, br, zstd", "gzip;q=1.0, BR ; q=0.5", "br;q=0.001"] {
            assert!(accepts(value), "{value}");
        }
        for value in [
            "",
            "gzip",
            "gzip, br;q=0",
            "br;q=0.000, gzip",
            "identity",
            "*",
            "brotli",
        ] {
            assert!(!accepts(value), "{value}");
        }
        assert!(!accepts_brotli(&HeaderMap::new()));
    }

    #[test]
    fn a_text_file_names_its_charset() {
        assert_eq!(content_type("app.js"), "text/javascript; charset=utf-8");
        assert_eq!(content_type("app.css"), "text/css; charset=utf-8");
        assert_eq!(content_type("version.json"), "application/json");
        assert_eq!(content_type("assets/inter.woff2"), "font/woff2");
    }
}
