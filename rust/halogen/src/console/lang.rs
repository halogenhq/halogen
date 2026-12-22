use std::io::ErrorKind;
use std::path::Path;

use laravel::console::{Console, command};
use laravel::prelude::*;
use serde::Serialize as _;
use serde_json::ser::PrettyFormatter;
use serde_json::{Map, Serializer, Value};

use crate::i18n::{self, PLURAL_CATEGORIES};

/// Add Halogen's messages to a language file to translate, as `lang:publish` adds Laravel's.
#[command("halogen:lang")]
pub(super) async fn lang(
    /// The language to translate into, such as `es` or `pt_BR`.
    #[arg()]
    locale: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    if let Some(problem) = i18n::tag_problem(&locale.replace('_', "-")) {
        console.error(problem);
        return Ok(1);
    }
    let directory = laravel::config().app.base_path.join("lang");
    let file = file_for(&locale, &directory).unwrap_or_else(|| format!("{locale}.json"));
    if i18n::is_shipped(&locale) {
        console.info(format!("Halogen has its own messages for `{locale}`."));
        return Ok(0);
    }
    let path = directory.join(&file);
    let mut translations = match std::fs::read(&path) {
        Err(error) if error.kind() == ErrorKind::NotFound => Map::new(),
        json => serde_json::from_slice(&json?).with_context(|| format!("failed to read `lang/{file}`"))?,
    };
    let before = translations.len();
    add(&mut translations, &i18n::plural_categories(&locale));
    let added = translations.len() - before;
    std::fs::create_dir_all(&directory).context("failed to create `lang`")?;
    std::fs::write(&path, to_json(translations)?).with_context(|| format!("failed to write `lang/{file}`"))?;
    match added {
        0 => console.info(format!("No messages to add to `lang/{file}`.")),
        1 => console.success(format!("1 message added to `lang/{file}`.")),
        added => console.success(format!("{added} messages added to `lang/{file}`.")),
    }
    Ok(0)
}

fn add(translations: &mut Map<String, Value>, categories: &[&str]) {
    for (text, is_counted) in i18n::english_texts() {
        translations.entry(text).or_insert_with(|| {
            if is_counted {
                categories.iter().map(|category| (*category, "")).collect()
            } else {
                "".into()
            }
        });
    }
}

// The language's file as the directory spells it, such as `pt_BR.json` for `pt-br`.
fn file_for(locale: &str, directory: &Path) -> Option<String> {
    let normalize = |name: &str| name.replace('_', "-").to_ascii_lowercase();
    std::fs::read_dir(directory)
        .ok()?
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .find(|file| {
            file.strip_suffix(".json")
                .is_some_and(|name| normalize(name) == normalize(locale))
        })
}

// In the order that `lang:publish` writes, so that running the two in turn leaves the file alone.
fn to_json(translations: Map<String, Value>) -> laravel::Result<Vec<u8>> {
    let mut sorted: Vec<(String, Value)> = translations.into_iter().collect();
    sorted.sort_by_cached_key(|(text, _)| (text.to_lowercase(), text.clone()));
    let sorted: Map<String, Value> = sorted
        .into_iter()
        .map(|(text, value)| match value {
            Value::Object(forms) => {
                let mut forms: Vec<(String, Value)> = forms.into_iter().collect();
                // `None`, an exact number such as `=0`, sorts first.
                forms.sort_by_key(|(form, _)| PLURAL_CATEGORIES.iter().position(|category| category == form));
                (text, forms.into_iter().collect())
            }
            value => (text, value),
        })
        .collect();
    let mut json = Vec::new();
    sorted.serialize(&mut Serializer::with_formatter(
        &mut json,
        PrettyFormatter::with_indent(b"    "),
    ))?;
    json.push(b'\n');
    Ok(json)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_language_file_gains_the_messages_that_it_lacks() {
        let Value::Object(mut translations) = json!({ "Zebra": "Зебра", "Save": "Сохранить" }) else {
            unreachable!()
        };
        add(&mut translations, &["one", "few", "many", "other"]);
        assert_eq!(translations["Save"], "Сохранить", "a translation stays");
        assert_eq!(translations["Cancel"], "");
        let forms = translations.values().find(|value| value.is_object()).unwrap();
        assert_eq!(forms, &json!({ "one": "", "few": "", "many": "", "other": "" }));
        let written = String::from_utf8(to_json(translations).unwrap()).unwrap();
        assert!(written.find("\"Cancel\"") < written.find("\"Save\"") && written.ends_with("\n}\n"));
    }
}
