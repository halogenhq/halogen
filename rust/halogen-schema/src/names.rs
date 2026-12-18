//! The contract's naming rule (`contract/README.md`, "Wire IDs"): how a resource's slug and labels, an
//! action's ID, a widget's name and a page's or a cluster's slug and title derive from the name that
//! the host declares, and the keys of tabs, wizard steps, lazy sections, relation groups and actions
//! from their labels, the same in every language, and how an ability that a panel checks is named.
//! Halogen's macros derive a type's IDs at compile time and its builders a model's labels and a label's
//! key at boot, all through these functions, and `conformance/vectors/names.json` and
//! `ability-names.json` hold the cases that every language passes.

/// The words of a declared name: each run of letters and digits, split before a capital that
/// follows a lowercase letter or a digit, and before the last capital of a run of capitals when a
/// lowercase letter follows it, each in lowercase. `HttpLog` and `HTTPLog` are both `http log`,
/// and `OAuthClient` is `o auth client`.
pub fn words(name: &str) -> Vec<String> {
    let name = name.strip_prefix("r#").unwrap_or(name);
    let chars: Vec<char> = name.chars().collect();
    let mut words = Vec::new();
    let mut word = String::new();
    for (index, &c) in chars.iter().enumerate() {
        if !c.is_alphanumeric() {
            words.extend((!word.is_empty()).then(|| std::mem::take(&mut word)));
            continue;
        }
        let starts_word = c.is_uppercase()
            && !word.is_empty()
            && match chars[index - 1] {
                previous if previous.is_lowercase() || previous.is_numeric() => true,
                previous => previous.is_uppercase() && chars.get(index + 1).is_some_and(|next| next.is_lowercase()),
            };
        if starts_word {
            words.push(std::mem::take(&mut word));
        }
        word.extend(c.to_lowercase());
    }
    words.extend((!word.is_empty()).then_some(word));
    words
}

/// A declared name or a label in kebab case, its [`words`] joined by dashes: an action's ID, a
/// widget's name, a page's or a cluster's slug, and the key of a label: a tab's, a wizard step's, a
/// lazy section's, a relation group's and the name of an action built from its label.
/// `PublishSelected` is `publish-selected`, and "View on blog" is `view-on-blog`.
pub fn kebab(name: &str) -> String {
    words(name).join("-")
}

/// A declared name as a title, its [`words`] each with a capital first: a page's or a cluster's title.
/// `SiteSettings` is "Site Settings".
pub fn headline(name: &str) -> String {
    title(&words(name).join(" "))
}

/// `text` with its last word in the plural of `pluralizer` 0.6's English rules, the plural of the npm
/// package `pluralize`, which keeps an uncountable word as it is: `blog-post` is `blog-posts`, `staff
/// member` is `staff members`, and `media` stays `media`. A word ends at a space or a dash.
pub fn plural(text: &str) -> String {
    let start = text.rfind([' ', '-']).map_or(0, |index| index + 1);
    let (stem, word) = text.split_at(start);
    if word.is_empty() {
        text.to_owned()
    } else {
        format!("{stem}{}", pluralizer::pluralize(word, 2, false))
    }
}

/// `text` with the first letter of each word as a capital and the rest as they are, a word starting
/// after a character that is neither a letter, a digit nor an apostrophe: a resource's navigation label.
/// `blog posts` is "Blog Posts".
pub fn title(text: &str) -> String {
    let mut title = String::with_capacity(text.len());
    let mut starts_word = true;
    for c in text.chars() {
        if starts_word {
            title.extend(c.to_uppercase());
        } else {
            title.push(c);
        }
        starts_word = !(c.is_alphanumeric() || c == '\'' || c == '’');
    }
    title
}

/// Whether `id` is in kebab case, as every wire ID is: words of lowercase ASCII letters and digits
/// joined by single dashes, such as `blog-posts` or `top10-posts`.
pub fn is_kebab(id: &str) -> bool {
    !id.is_empty()
        && id
            .split('-')
            .all(|word| !word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()))
}

/// The name of the ability that `owner`'s `method` decides, `Owner::method`, as
/// `conformance/vectors/ability-names.json` holds its cases. The owner is an identifier, an ASCII
/// letter and then ASCII letters, digits and underscores, such as `PostPolicy` or `policies`. The
/// method is in snake case, a lowercase ASCII letter and then lowercase ASCII letters, digits and
/// underscores, such as `view_fee`. Anything else names nothing.
///
/// # Errors
///
/// Why `owner` and `method` name nothing, such as `the method isn't in snake case`.
pub fn ability(owner: &str, method: &str) -> Result<String, &'static str> {
    let is_identifier = |name: &str, first: fn(&u8) -> bool, rest: fn(&u8) -> bool| {
        let mut bytes = name.bytes();
        bytes.next().is_some_and(|byte| first(&byte)) && bytes.all(|byte| rest(&byte))
    };
    if owner.is_empty() {
        return Err("no owner");
    }
    if method.is_empty() {
        return Err("no method");
    }
    if !is_identifier(owner, u8::is_ascii_alphabetic, |byte| {
        byte.is_ascii_alphanumeric() || *byte == b'_'
    }) {
        return Err("the owner isn't an identifier");
    }
    if !is_identifier(method, u8::is_ascii_lowercase, |byte| {
        byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'_'
    }) {
        return Err("the method isn't in snake case");
    }
    Ok(format!("{owner}::{method}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_of_capitals_is_one_word() {
        assert_eq!(kebab("HttpLog"), "http-log");
        assert_eq!(kebab("HTTPLog"), "http-log");
        assert_eq!(kebab("OAuthClient"), "o-auth-client");
        assert_eq!(kebab("PublishSelected"), "publish-selected");
        assert_eq!(kebab("ChangeAuthor2"), "change-author2");
        assert_eq!(kebab("Top10Posts"), "top10-posts");
        assert_eq!(kebab("r#Type"), "type");
        assert_eq!(kebab("API"), "api");
        assert_eq!(kebab(""), "");
    }

    #[test]
    fn a_label_splits_at_every_other_character() {
        assert_eq!(kebab("View on blog"), "view-on-blog");
        assert_eq!(kebab("  Préview — draft "), "préview-draft");
        assert_eq!(kebab("Dates, words and comments"), "dates-words-and-comments");
        assert_eq!(kebab("Open original URL"), "open-original-url");
        assert_eq!(kebab("SEO"), "seo");
        assert_eq!(kebab("Editor's notes"), "editor-s-notes");
        assert_eq!(kebab("GitHub"), "git-hub");
    }

    #[test]
    fn titles_and_plurals_change_the_last_word_or_each_first_letter() {
        assert_eq!(headline("SiteSettings"), "Site Settings");
        assert_eq!(headline("HTTPLog"), "Http Log");
        assert_eq!(plural("blog-post"), "blog-posts");
        assert_eq!(plural("staff member"), "staff members");
        assert_eq!(plural("person"), "people");
        assert_eq!(plural("media"), "media");
        assert_eq!(plural(""), "");
        assert_eq!(title("blog posts"), "Blog Posts");
        assert_eq!(title("bài viết"), "Bài Viết");
        assert_eq!(title("API keys"), "API Keys");
        assert_eq!(title("o'neil's first-class"), "O'neil's First-Class");
    }

    #[test]
    fn an_id_is_lowercase_ascii_words_joined_by_dashes() {
        assert!(is_kebab("blog-posts"));
        assert!(is_kebab("top10-posts"));
        for id in [
            "",
            "Posts",
            "blog_posts",
            "blog--posts",
            "-posts",
            "posts-",
            "café",
            "site/settings",
        ] {
            assert!(!is_kebab(id), "{id}");
        }
    }
}
