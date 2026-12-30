// What the panel tells the browser of a stored file, and how it serves a PDF.
//
// An `openable` file shows in the page only when its first bytes are those of an image, a PDF, audio or video. A name,
// an extension and the type that a disk reports are the uploader's to choose, so none of them counts, and HTML, SVG and
// XML are only ever downloads.

use laravel::http::header;
use laravel::prelude::*;
use laravel::storage::{InvalidPath, NotFound, ReadFile};
use laravel::stream::{StreamExt, iter, once};
use laravel::time::{RoundMode, Timestamp, TimestampRound, ToSpan, Unit};
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::events::PANEL;
use crate::form::FileStorage;
use crate::resource::keys::UNRESERVED;
use crate::schema::props::{FileDetails, FileViewer};

pub(crate) const PDF_PATH: &str = "/uploads/pdf";

// The longest signature lies within them: the document type of a WebM file's header.
const HEAD: usize = 64;

const CONCURRENT_READS: usize = 8;

const LINK_LIFETIME_MINUTES: i64 = 30;

const LINK_STEP_MINUTES: i64 = 5;

const PDF: &str = "application/pdf";

const PDF_PURPOSE: &str = "halogen.pdf";

/// The type and the viewer of a file that starts with `head`, or none for one that the panel only downloads.
/// `conformance/vectors/file-types.json` holds the cases that every language answers alike.
fn viewed_as(head: &[u8]) -> Option<(&'static str, FileViewer)> {
    let head = &head[..head.len().min(HEAD)];
    let holds = |word: &[u8]| head.windows(word.len()).any(|window| window == word);
    let kind_at = |start: usize, end: usize| head.get(start..end).unwrap_or_default();
    Some(match head {
        [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n', ..] => ("image/png", FileViewer::Image),
        [0xff, 0xd8, 0xff, ..] => ("image/jpeg", FileViewer::Image),
        [b'G', b'I', b'F', b'8', b'7' | b'9', b'a', ..] => ("image/gif", FileViewer::Image),
        [b'%', b'P', b'D', b'F', b'-', ..] => (PDF, FileViewer::Pdf),
        [b'R', b'I', b'F', b'F', ..] => match kind_at(8, 12) {
            b"WEBP" => ("image/webp", FileViewer::Image),
            b"WAVE" => ("audio/wav", FileViewer::Audio),
            _ => return None,
        },
        [0x1a, 0x45, 0xdf, 0xa3, ..] if holds(b"\x42\x82\x84webm") => ("video/webm", FileViewer::Video),
        [b'O', b'g', b'g', b'S', ..] if holds(b"OpusHead") || holds(b"\x01vorbis") => ("audio/ogg", FileViewer::Audio),
        [b'f', b'L', b'a', b'C', ..] => ("audio/flac", FileViewer::Audio),
        [b'I', b'D', b'3', ..] => ("audio/mpeg", FileViewer::Audio),
        // A frame of layer III with a version, a bitrate and a sample rate that exist.
        [0xff, version, rates, ..]
            if version & 0xe6 == 0xe2
                && version & 0x18 != 0x08
                && !matches!(rates >> 4, 0 | 15)
                && rates & 0x0c != 0x0c =>
        {
            ("audio/mpeg", FileViewer::Audio)
        }
        _ if kind_at(4, 8) == b"ftyp" => match kind_at(8, 12) {
            b"avif" | b"avis" => ("image/avif", FileViewer::Image),
            b"M4A " | b"M4B " => ("audio/mp4", FileViewer::Audio),
            b"qt  " => ("video/quicktime", FileViewer::Video),
            b"isom" | b"iso2" | b"iso3" | b"iso4" | b"iso5" | b"iso6" | b"mp41" | b"mp42" | b"avc1" | b"dash"
            | b"M4V " | b"MSNV" => ("video/mp4", FileViewer::Video),
            _ => return None,
        },
        _ => return None,
    })
}

/// What the browser may know of the file at `path` of `storage`, which its record keeps the name `name` of. The caller
/// checks that the user may see it. A file that the disk lacks has its name alone, and one that the disk can't read
/// only downloads.
///
/// # Errors
///
/// When the disk can't sign a URL.
pub(crate) async fn file_details(
    storage: &FileStorage,
    path: &str,
    name: Option<&str>,
) -> laravel::Result<FileDetails> {
    let name = name
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| path.rsplit('/').next().unwrap_or(path));
    let mut details = FileDetails {
        name: name.to_owned(),
        ..FileDetails::default()
    };
    let disk = storage.disk()?;
    let read = async {
        let mut file = disk.read_stream(path).await?;
        let viewed = viewed_as(&head_of(&mut file).await?);
        Ok::<_, laravel::Error>((file.metadata.size, viewed))
    };
    let (size, viewed) = match read.await {
        Ok((size, viewed)) => (Some(size), viewed),
        Err(error) if error.is::<NotFound>() || error.is::<InvalidPath>() => return Ok(details),
        Err(error) => {
            laravel::report(error);
            (None, None)
        }
    };
    let expires = link_end()?;
    details.size = size;
    details.expires_at = Some(expires.as_second());
    details.download_url = Some(disk.download(path)?.name(name).temporary_url(expires).await?);
    if let Some((mime_type, viewer)) = viewed {
        let url = match viewer {
            FileViewer::Pdf => pdf_url(storage, path, name, expires)?,
            _ => {
                let shown = disk.response(path)?.name(name).content_type(mime_type);
                Some(shown.temporary_url(expires).await?)
            }
        };
        if url.is_some() {
            details.mime_type = Some(mime_type.to_owned());
            details.viewer = Some(viewer);
            details.url = url;
        }
    }
    Ok(details)
}

/// [`file_details`] of each of `files`, in order, a few at a time.
pub(crate) async fn all_file_details<'a>(
    storage: &FileStorage,
    files: impl IntoIterator<Item = (&'a str, Option<&'a str>)>,
) -> laravel::Result<Vec<FileDetails>> {
    let reads: Vec<_> = files
        .into_iter()
        .map(|(path, name)| file_details(storage, path, name))
        .collect();
    let read: Vec<_> = iter(reads).buffered(CONCURRENT_READS).collect().await;
    read.into_iter().collect()
}

/// The images of an entry's or a column's `value`, one path or a list of them: an object with its details for each file
/// whose bytes are an image's, and its URL alone for any other. `checks` leaves out the files that the disk lacks.
pub(crate) async fn openable_images(storage: &FileStorage, value: Value, checks: bool) -> laravel::Result<Value> {
    let image = async |path: String| -> laravel::Result<Option<Value>> {
        let details = file_details(storage, &path, None).await?;
        if details.viewer == Some(FileViewer::Image) {
            return Ok(Some(serde_json::to_value(details)?));
        }
        if checks && details.download_url.is_none() {
            return Ok(None);
        }
        Ok(Some(Value::String(storage.url(&path).await?)))
    };
    match value {
        Value::String(path) => Ok(image(path).await?.unwrap_or_default()),
        Value::Array(paths) => {
            let reads: Vec<_> = paths
                .into_iter()
                .filter_map(|path| match path {
                    Value::String(path) => Some(image(path)),
                    _ => None,
                })
                .collect();
            let read: Vec<_> = iter(reads).buffered(CONCURRENT_READS).collect().await;
            let images: laravel::Result<Vec<_>> = read.into_iter().collect();
            Ok(images?.into_iter().flatten().collect())
        }
        other => Ok(other),
    }
}

async fn head_of(file: &mut ReadFile) -> laravel::Result<Vec<u8>> {
    let mut head = Vec::new();
    while head.len() < HEAD
        && let Some(chunk) = file.stream.next().await
    {
        head.extend_from_slice(&chunk?);
    }
    Ok(head)
}

/// When a link that is signed now ends. It is a multiple of five minutes, so a page that loads again gets the links that
/// it has, and the browser keeps their images.
pub(crate) fn link_end() -> laravel::Result<Timestamp> {
    link_end_from(laravel::now().timestamp())
}

fn link_end_from(now: Timestamp) -> laravel::Result<Timestamp> {
    let step = TimestampRound::new()
        .smallest(Unit::Minute)
        .increment(LINK_STEP_MINUTES)
        .mode(RoundMode::Trunc);
    Ok(now
        .checked_add((LINK_LIFETIME_MINUTES + LINK_STEP_MINUTES).minutes())?
        .round(step)?)
}

// Names the file of a PDF's URL, as a disk's signature does in the framework's. `purpose` keeps any other value that the
// application encrypts from standing for one.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PdfToken {
    purpose: String,
    disk: Option<String>,
    path: String,
    name: String,
    expires: i64,
}

// A disk serves its files in a sandbox, in which WebKit draws no PDF, and from a bucket's origin, which the panel's
// policy frames nothing of, so the panel serves the PDFs itself. None outside a panel.
fn pdf_url(storage: &FileStorage, path: &str, name: &str, expires: Timestamp) -> laravel::Result<Option<String>> {
    let Some(panel) = laravel::context::get_hidden::<String>(PANEL) else {
        return Ok(None);
    };
    let token = laravel::crypt::encrypt(PdfToken {
        purpose: PDF_PURPOSE.to_owned(),
        disk: storage.named().map(str::to_owned),
        path: path.to_owned(),
        name: name.to_owned(),
        expires: expires.as_second(),
    })?;
    Ok(Some(format!(
        "{}{PDF_PATH}?file={}",
        panel.trim_end_matches('/'),
        utf8_percent_encode(&token, NON_ALPHANUMERIC)
    )))
}

#[laravel::query]
pub(crate) struct PdfQuery {
    file: Option<String>,
}

// The token is the authorization, as a signed URL's signature is, so the route has no session. Every refusal is the same
// `404`. The file is read again, since another may have taken its path since the page showed.
pub(crate) async fn show_pdf(Query(query): Query<PdfQuery>) -> laravel::Result<Response> {
    let not_found = || laravel::abort(404);
    let token = query
        .file
        .and_then(|token| laravel::crypt::decrypt::<PdfToken>(&token).ok())
        .filter(|token| token.purpose == PDF_PURPOSE && token.expires > laravel::now().timestamp().as_second())
        .ok_or_else(not_found)?;
    let disk = crate::form::disk(token.disk.as_deref())?;
    let mut file = match disk.read_stream(&token.path).await {
        Err(error) if error.is::<NotFound>() || error.is::<InvalidPath>() => return Err(not_found()),
        file => file?,
    };
    let head = head_of(&mut file).await?;
    if !matches!(viewed_as(&head), Some((PDF, _))) {
        return Err(not_found());
    }
    let size = file.metadata.size;
    let name = utf8_percent_encode(&token.name, UNRESERVED);
    let body = laravel::axum::body::Body::from_stream(once(async move { Ok(head.into()) }).chain(file.stream));
    let headers = [
        (header::CONTENT_TYPE, PDF.to_owned()),
        (header::CONTENT_LENGTH, size.to_string()),
        (header::CONTENT_DISPOSITION, format!("inline; filename*=UTF-8''{name}")),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
        // Without `sandbox`, in which WebKit draws no PDF.
        (
            header::CONTENT_SECURITY_POLICY,
            "default-src 'none'; base-uri 'none'; form-action 'none'".to_owned(),
        ),
        (header::REFERRER_POLICY, "no-referrer".to_owned()),
        (header::CACHE_CONTROL, "private, no-store".to_owned()),
    ];
    Ok((headers, body).into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct Vectors {
        cases: Vec<Case>,
    }

    #[derive(Deserialize)]
    struct Case {
        name: String,
        bytes: String,
        #[serde(rename = "type")]
        mime_type: Option<String>,
        viewer: Option<FileViewer>,
    }

    #[test]
    fn a_files_first_bytes_say_how_it_shows() {
        let vectors: Vectors =
            serde_json::from_str(include_str!("../../../conformance/vectors/file-types.json")).unwrap();
        assert!(!vectors.cases.is_empty());
        for case in vectors.cases {
            let head: Vec<u8> = (0..case.bytes.len())
                .step_by(2)
                .map(|at| u8::from_str_radix(&case.bytes[at..at + 2], 16).unwrap())
                .collect();
            let shown = viewed_as(&head).map(|(mime_type, viewer)| (mime_type.to_owned(), viewer));
            assert_eq!(shown, case.mime_type.zip(case.viewer), "{}", case.name);
        }
    }

    #[test]
    fn a_link_ends_on_a_multiple_of_five_minutes() {
        #[derive(Deserialize)]
        struct Ends {
            cases: Vec<End>,
        }

        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct End {
            now: Timestamp,
            expires_at: Timestamp,
        }

        let vectors: Ends = serde_json::from_str(include_str!("../../../conformance/vectors/file-links.json")).unwrap();
        assert!(!vectors.cases.is_empty());
        for case in vectors.cases {
            assert_eq!(link_end_from(case.now).unwrap(), case.expires_at, "{}", case.now);
        }
    }
}
