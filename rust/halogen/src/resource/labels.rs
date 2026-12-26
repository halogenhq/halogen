use crate::i18n::Label;
use laravel::str::Str;

use crate::schema::names;

/// The names a resource shows for its model, derived from the model's declared name by the contract's
/// naming rule (`halogen_schema::names`, with the plurals of [`Str::plural`]): the records of `BlogPost` are listed at `blog-posts` under
/// "Blog Posts", and each is a "blog post". A run of capitals is one word, so `HttpLog` and `HTTPLog`
/// both list at `http-logs` as "http log": a name with an acronym declares its labels.
///
/// Each label is a [`Label`], which reads in the request's locale. The labels that follow from another derive from
/// its English words, and each has a translation of its own, as "article", "articles" and "Articles".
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
        Self::derived(plural(&words.join("-")), &words.join(" "))
    }

    fn derived(slug: String, model_label: &str) -> Self {
        let plural_model_label = plural(model_label);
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
        Self::derived(self.slug, &label.into().english())
    }

    /// Sets the name of many records. The navigation label follows from it.
    pub fn plural_model_label(mut self, label: impl Into<Label>) -> Self {
        self.plural_model_label = label.into();
        self.navigation_label = names::title(&self.plural_model_label.english()).into();
        self
    }

    /// Sets the label of the sidebar item, which defaults to the plural model label in title case.
    pub fn navigation_label(mut self, label: impl Into<Label>) -> Self {
        self.navigation_label = label.into();
        self
    }
}

// The last word alone, which ends at a space or a dash.
fn plural(text: &str) -> String {
    let start = text.rfind([' ', '-']).map_or(0, |index| index + 1);
    let (stem, word) = text.split_at(start);
    format!("{stem}{}", word.plural())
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
    fn labels_follow_the_ones_that_a_resource_declares() {
        let vectors: Value = serde_json::from_str(include_str!("../../../../conformance/vectors/names.json"))
            .expect("the naming vectors are JSON");
        let cases = vectors["declared"].as_array().expect("the cases of declared labels");
        assert!(!cases.is_empty());
        for case in cases {
            let declares = &case["declares"];
            let mut labels = Labels::new("Post");
            if let Some(label) = declares["modelLabel"].as_str() {
                labels = labels.model_label(label);
            }
            if let Some(label) = declares["pluralModelLabel"].as_str() {
                labels = labels.plural_model_label(label);
            }
            if let Some(label) = declares["navigationLabel"].as_str() {
                labels = labels.navigation_label(label);
            }
            let derived = serde_json::json!({
                "declares": declares,
                "modelLabel": labels.model_label.text(),
                "pluralModelLabel": labels.plural_model_label.text(),
                "navigationLabel": labels.navigation_label.text(),
            });
            assert_eq!(&derived, case, "{declares}");
            assert_eq!(labels.slug, "posts", "{declares}");
        }
    }

    #[test]
    fn a_resource_sets_its_own_slug() {
        assert_eq!(Labels::new("Person").slug("staff").slug, "staff");
    }
}
