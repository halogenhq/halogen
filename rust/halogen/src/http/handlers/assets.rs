use std::borrow::Cow;

use laravel::http::{HeaderMap, header};
use laravel::prelude::*;
use mime_guess::mime;

use crate::Renderer;
use crate::api::etag::none_match_fails;
use crate::renderer::{bundle_file, namespace};

// Vite names every file in `assets/` by its content hash, and the chunks import each other by those names, so they are
// immutable at any URL.
//
// A client that accepts Brotli gets the copy that the build compressed, `app.js.br` beside `app.js`. Any other gets the
// plain file, as does each file that the renderer ships no copy of, which the route's middleware compresses.
pub(crate) async fn show<R: Renderer>(Params(path): Params<String>, request: Request) -> laravel::Result<Response> {
    let plain = bundle_file::<R>(&path).ok_or_else(|| laravel::abort(404))?;
    let url = laravel::url::vendor_asset(&namespace(R::ID), &path);
    let hash = url.split_once("?id=").map_or("", |(_, hash)| hash);
    let versioned = path.starts_with("assets/")
        || request
            .uri()
            .query()
            .is_some_and(|query| query.split('&').any(|pair| pair.strip_prefix("id=") == Some(hash)));
    let cache_control = if versioned {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    // Weak, since the compressed body and the plain one are the same file.
    let etag = format!("W/\"{hash}\"");
    let headers = [
        (header::CACHE_CONTROL, cache_control),
        (header::ETAG, etag.as_str()),
        (header::VARY, "Accept-Encoding"),
    ];
    if request
        .header(header::IF_NONE_MATCH)
        .is_some_and(|asked| none_match_fails(asked, hash))
    {
        return Ok((StatusCode::NOT_MODIFIED, headers).into_response());
    }
    let compressed = accepts_brotli(request.headers())
        .then(|| bundle_file::<R>(&format!("{path}.br")))
        .flatten();
    let brotli = compressed.is_some();
    let content_type = [(header::CONTENT_TYPE, content_type(&path))];
    let response = match compressed.unwrap_or(plain) {
        Cow::Borrowed(contents) => (headers, content_type, contents).into_response(),
        Cow::Owned(contents) => (headers, content_type, contents).into_response(),
    };
    Ok(if brotli {
        response.with_header(header::CONTENT_ENCODING, "br")
    } else {
        response
    })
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
