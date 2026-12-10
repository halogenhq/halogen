//! The attached images of a Markdown editor: Markdown images whose destination is an upload's token
//! until the save stores the file, and then the file's public URL.

use pulldown_cmark::{Event, Options, Parser, Tag};

/// The destinations of the images of `text`, in order, with those of reference images resolved.
fn images(text: &str) -> Vec<String> {
    Parser::new_ext(text, Options::all())
        .filter_map(|event| match event {
            Event::Start(Tag::Image { dest_url, .. }) => Some(dest_url.into_string()),
            _ => None,
        })
        .collect()
}

/// Whether `destination` is an upload's token: laravel's encrypted payload, in standard base64,
/// which no URL or file name of an image is.
fn is_token(destination: &str) -> bool {
    destination.len() >= 64
        && destination
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"+/=".contains(&byte))
}

/// The attachment that an image's `destination` is: a token, or the path of a file on the disk
/// whose URLs start with `base`. An image from anywhere else isn't one.
fn attachment(destination: &str, base: &str) -> Option<String> {
    if is_token(destination) {
        return Some(destination.to_owned());
    }
    destination
        .strip_prefix(base)
        .filter(|path| !base.is_empty() && !path.is_empty())
        .map(str::to_owned)
}

/// The paths and tokens of the attachments that `text` holds.
pub(crate) fn attachment_ids(text: &str, base: &str) -> Vec<String> {
    images(text)
        .iter()
        .filter_map(|destination| attachment(destination, base))
        .collect()
}

/// Puts in `text`, in place of each attachment's destination, the URL that `resolve` gives its path
/// or token.
pub(crate) fn attach(text: &mut String, base: &str, resolve: impl Fn(&str) -> Option<(String, Option<String>)>) {
    for destination in images(text) {
        let Some(id) = attachment(&destination, base) else {
            continue;
        };
        if let Some((_, Some(url))) = resolve(&id)
            && url != destination
        {
            *text = text.replace(&destination, &url);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "https://forge.test/storage/";

    fn token(seed: char) -> String {
        std::iter::repeat_n(seed, 80).collect::<String>() + "=="
    }

    #[test]
    fn the_attachments_are_tokens_and_the_disks_own_images() {
        let text = format!(
            "![shot]({}) and ![old]({BASE}comments/a.png)\n\n![elsewhere](https://elsewhere.test/b.png) \
             ![relative](images/c.png) [link]({BASE}comments/d.png)\n\n![ref][r]\n\n[r]: {BASE}comments/e.png",
            token('A')
        );
        assert_eq!(
            attachment_ids(&text, BASE),
            [token('A'), "comments/a.png".into(), "comments/e.png".into()]
        );
        assert_eq!(attachment_ids(&text, ""), [token('A')], "no disk, no stored image");
    }

    #[test]
    fn a_saved_attachment_takes_its_url() {
        let mut text = format!("![shot]({}) ![old]({BASE}comments/a.png)", token('B'));
        attach(&mut text, BASE, |id| match id {
            id if id == token('B') => Some(("comments/new.png".into(), Some(format!("{BASE}comments/new.png")))),
            "comments/a.png" => Some(("comments/a.png".into(), Some(format!("{BASE}comments/a.png")))),
            _ => None,
        });
        assert_eq!(
            text,
            format!("![shot]({BASE}comments/new.png) ![old]({BASE}comments/a.png)")
        );
    }
}
