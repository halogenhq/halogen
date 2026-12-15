use pulldown_cmark::{Event, Options, Parser, Tag};

fn images(text: &str) -> Vec<String> {
    Parser::new_ext(text, Options::all())
        .filter_map(|event| match event {
            Event::Start(Tag::Image { dest_url, .. }) => Some(dest_url.into_string()),
            _ => None,
        })
        .collect()
}

// An upload's token is laravel's encrypted payload in standard base64, which no URL or file name of an image is.
fn is_token(destination: &str) -> bool {
    destination.len() >= 64
        && destination
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"+/=".contains(&byte))
}

fn attachment(destination: &str, base: &str) -> Option<String> {
    if is_token(destination) {
        return Some(destination.to_owned());
    }
    destination
        .strip_prefix(base)
        .filter(|path| !base.is_empty() && !path.is_empty())
        .map(str::to_owned)
}

pub(crate) fn attachment_ids(text: &str, base: &str) -> Vec<String> {
    images(text)
        .iter()
        .filter_map(|destination| attachment(destination, base))
        .collect()
}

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
