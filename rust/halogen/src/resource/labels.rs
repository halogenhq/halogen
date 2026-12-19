use crate::i18n::Label;
use crate::schema::names;

/// The names a resource shows for its model, derived from the model's declared name by the contract's
/// naming rule (`halogen_schema::names`): the records of `BlogPost` are listed at `blog-posts` under
/// "Blog Posts", and each is a "blog post". A run of capitals is one word, so `HttpLog` and `HTTPLog`
/// both list at `http-logs` as "http log": a name with an acronym declares its labels.
///
/// A label may be a key of a [`Catalog`](crate::i18n::Catalog), which resolves in the request's
/// locale. Halogen derives no plural or navigation label from a key, since a translation is
/// never pluralized or recased: they follow the key unless they are set too.
#[derive(Debug, Clone)]
pub struct Labels {
    /// The URL segment, as in `blog-posts`.
    pub slug: String,
    /// The name of one record, as in "blog post".
    pub model_label: Label,
    /// The name of many records, as in "blog posts".
    pub plural_model_label: Label,
    /// The label of the sidebar item, as in "Blog Posts".
    pub navigation_label: Label,
}

impl Labels {
    /// The names derived from the model's declared name, such as `BlogPost`.
    pub fn new(model: &str) -> Self {
        let words = names::words(model);
        Self::derived(names::plural(&words.join("-")), &words.join(" "))
    }

    fn derived(slug: String, model_label: &str) -> Self {
        let plural_model_label = names::plural(model_label);
        Self {
            slug,
            model_label: model_label.into(),
            navigation_label: names::title(&plural_model_label).into(),
            plural_model_label: plural_model_label.into(),
        }
    }

    /// Sets the URL segment, which defaults to the model's name in plural kebab case.
    pub fn slug(mut self, slug: &str) -> Self {
        self.slug = slug.to_owned();
        self
    }

    /// Sets the name of one record. The plural and the navigation label follow from it.
    pub fn model_label(self, label: impl Into<Label>) -> Self {
        let label = label.into();
        match label.words() {
            Some(words) => Self::derived(self.slug, words),
            None => Self {
                plural_model_label: label.clone(),
                navigation_label: label.clone(),
                model_label: label,
                ..self
            },
        }
    }

    /// Sets the name of many records. The navigation label follows from it.
    pub fn plural_model_label(mut self, label: impl Into<Label>) -> Self {
        let label = label.into();
        self.navigation_label = label
            .words()
            .map_or_else(|| label.clone(), |words| names::title(words).into());
        self.plural_model_label = label;
        self
    }

    /// Sets the label of the sidebar item, which defaults to the plural model label in title case.
    pub fn navigation_label(mut self, label: impl Into<Label>) -> Self {
        self.navigation_label = label.into();
        self
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;

    #[test]
    fn names_derive_by_the_contracts_rule() {
        let vectors: Value = serde_json::from_str(include_str!("../../../../conformance/vectors/names.json"))
            .expect("the naming vectors are JSON");
        let cases = vectors["cases"].as_array().expect("the naming cases");
        assert!(!cases.is_empty());
        for case in cases {
            let name = case["name"].as_str().expect("a case's name");
            let labels = Labels::new(name);
            let derived = serde_json::json!({
                "name": name,
                "id": names::kebab(name),
                "title": names::headline(name),
                "slug": labels.slug,
                "modelLabel": labels.model_label.text(),
                "pluralModelLabel": labels.plural_model_label.text(),
                "navigationLabel": labels.navigation_label.text(),
            });
            assert_eq!(&derived, case, "`{name}`");
        }
    }

    #[test]
    fn label_keys_derive_by_the_contracts_rule() {
        let vectors: Value = serde_json::from_str(include_str!("../../../../conformance/vectors/names.json"))
            .expect("the naming vectors are JSON");
        let cases = vectors["labels"].as_array().expect("the label cases");
        assert!(!cases.is_empty());
        for case in cases {
            let label = case["label"].as_str().expect("a case's label");
            assert_eq!(
                names::kebab(label),
                case["key"].as_str().expect("a case's key"),
                "{label:?}"
            );
        }
    }

    #[test]
    fn labels_follow_their_overrides() {
        let labels = Labels::new("Post").model_label("article");
        assert_eq!(labels.slug, "posts");
        assert_eq!(labels.plural_model_label.text(), "articles");
        assert_eq!(labels.navigation_label.text(), "Articles");

        let labels = Labels::new("Person")
            .slug("staff")
            .plural_model_label("staff")
            .navigation_label("Team");
        assert_eq!(labels.slug, "staff");
        assert_eq!(labels.model_label.text(), "person");
        assert_eq!(labels.plural_model_label.text(), "staff");
        assert_eq!(labels.navigation_label.text(), "Team");
    }

    #[derive(Clone, Copy)]
    enum Words {
        Draft,
        Drafts,
    }

    impl crate::i18n::Catalog for Words {
        const KEYS: &'static [Self] = &[Self::Draft, Self::Drafts];
        const LOCALES: &'static [(&'static str, &'static str)] =
            &[("en", r#"{ "draft": "draft", "drafts": "drafts" }"#)];

        fn key(self) -> &'static str {
            match self {
                Self::Draft => "draft",
                Self::Drafts => "drafts",
            }
        }

        fn messages() -> &'static crate::i18n::Messages {
            static MESSAGES: std::sync::LazyLock<crate::i18n::Messages> =
                std::sync::LazyLock::new(|| crate::i18n::Messages::new(Words::LOCALES));
            &MESSAGES
        }
    }

    #[test]
    fn labels_from_a_catalog_derive_nothing_from_its_messages() {
        let labels = Labels::new("Post").model_label(Words::Draft);
        assert_eq!(labels.slug, "posts");
        assert_eq!(labels.model_label.text(), "draft");
        assert_eq!(labels.plural_model_label.text(), "draft");
        assert_eq!(labels.navigation_label.text(), "draft");

        let labels = Labels::new("Post")
            .model_label(Words::Draft)
            .plural_model_label(Words::Drafts);
        assert_eq!(labels.plural_model_label.text(), "drafts");
        assert_eq!(labels.navigation_label.text(), "drafts");
    }
}
