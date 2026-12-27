//! The samples of docs/forms/tags-input.md.

pub mod key_value;

pub mod usage {
    //#region forms/tags-input/1
    use halogen::form::{Form, TagsInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components([TagsInput::new(Customer::tags)])
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns([TextColumn::new(Customer::name)])
        }
    }
    //#endregion forms/tags-input/1
}

pub mod tagsinputseparated {
    use crate::models::Product;
    use halogen::form::{Form, TagsInput};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/tags-input/3
            TagsInput::separated(Product::keywords, ",")
                .helper_text("Words shoppers search for, such as \"earbuds\"."),
            //#endregion forms/tags-input/3
        ])
    }
}

pub mod suggestions {
    use crate::models::Customer;
    use halogen::form::{Form, TagsInput};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/tags-input/suggestions
            TagsInput::new(Customer::tags).suggestions(["wholesale", "vip", "press"]),
            //#endregion forms/tags-input/suggestions
        ])
    }
}

pub mod without_new_tags {
    use crate::models::Customer;
    use halogen::form::{Form, TagsInput};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/tags-input/without-new-tags
            TagsInput::new(Customer::tags)
                .suggestions(["wholesale", "vip", "press"])
                .without_new_tags(),
            //#endregion forms/tags-input/without-new-tags
        ])
    }
}

pub mod new_tags_for {
    use crate::models::{Customer, TagPolicy};
    use halogen::form::{Form, TagsInput};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/tags-input/new-tags-for
            TagsInput::new(Customer::tags)
                .suggestions(["wholesale", "vip", "press"])
                .new_tags_for(TagPolicy::create),
            //#endregion forms/tags-input/new-tags-for
        ])
    }
}

pub mod empty_message {
    use crate::models::Customer;
    use halogen::form::{Form, TagsInput};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/tags-input/empty-message
            TagsInput::new(Customer::tags)
                .suggestions(["wholesale", "vip", "press"])
                .without_new_tags()
                .empty_message("No such tag. Ask an admin to add it."),
            //#endregion forms/tags-input/empty-message
        ])
    }
}

pub mod related {
    //#region forms/tags-input/related
    use halogen::form::{
        Change, Form, Read, RelatedOption, RelatedValue, Save, TagsInput,
    };
    use laravel::str::Str;

    use crate::models::{Product, Tag};

    /// A product's tags by name, which its `product_tag` rows hold.
    pub struct TagNames;

    impl RelatedValue<Product> for TagNames {
        type Value = Vec<String>;

        const SEARCHES: bool = true;

        async fn load(
            &self,
            products: &[&Product],
            _read: &Read,
        ) -> laravel::Result<Vec<Vec<String>>> {
            let mut names = Vec::with_capacity(products.len());
            for product in products {
                let tags = product.tags().query().get().await?;
                names.push(tags.into_iter().map(|tag| tag.name).collect());
            }
            Ok(names)
        }

        async fn search(
            &self,
            search: &str,
            _read: &Read,
        ) -> laravel::Result<Vec<RelatedOption>> {
            let tags = Tag::query()
                .filter(Tag::name.contains(search))
                .order_by(Tag::name.asc())
                .limit(20)
                .get()
                .await?;
            Ok(options(tags))
        }

        async fn labels(
            &self,
            names: &[String],
            _read: &Read,
        ) -> laravel::Result<Vec<RelatedOption>> {
            let tags = Tag::query()
                .filter(Tag::name.is_in(names.to_vec()))
                .get()
                .await?;
            Ok(options(tags))
        }

        async fn save(
            &self,
            product: &Product,
            names: Vec<String>,
            _save: &Save<'_>,
        ) -> laravel::Result<Option<Change>> {
            let mut keys = Vec::with_capacity(names.len());
            for name in names {
                let slug = name.slug();
                let named = Tag::name.eq(&name).or(Tag::slug.eq(&slug));
                let tag = match Tag::query().filter(named).first().await? {
                    Some(tag) => tag,
                    None => Tag::create().slug(slug).name(name).await?,
                };
                keys.push(tag.id);
            }
            product.tags().sync(keys).await?;
            Ok(None)
        }
    }

    fn options(tags: Vec<Tag>) -> Vec<RelatedOption> {
        tags.into_iter()
            .map(|tag| RelatedOption::new(tag.name.clone(), tag.name))
            .collect()
    }

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([TagsInput::related("tag_names", TagNames)])
    }
    //#endregion forms/tags-input/related
}

pub mod search_debounce {
    use super::related::TagNames;
    use crate::models::Product;
    use halogen::form::{Form, TagsInput};
    use std::time::Duration;
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/tags-input/search-debounce
            TagsInput::related("tag_names", TagNames)
                .search_debounce(Duration::from_millis(500)),
            //#endregion forms/tags-input/search-debounce
        ])
    }
}

pub mod default {
    use crate::models::Customer;
    use halogen::form::{Form, TagsInput};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/tags-input/default
            TagsInput::new(Customer::tags).default(["wholesale"]),
            //#endregion forms/tags-input/default
        ])
    }
}

pub mod split_keys {
    use crate::models::Customer;
    use halogen::form::{Form, SplitKey, TagsInput};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/tags-input/4
            TagsInput::new(Customer::tags).split_keys([SplitKey::Comma, SplitKey::Space]),
            //#endregion forms/tags-input/4
        ])
    }
}

pub mod tag_prefix {
    use crate::models::Customer;
    use halogen::form::{Form, TagsInput};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/tags-input/5
            TagsInput::new(Customer::tags).tag_prefix("#"),
            //#endregion forms/tags-input/5
        ])
    }
}

pub mod tag_suffix {
    use crate::models::Customer;
    use halogen::form::{Form, TagsInput};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/tags-input/6
            TagsInput::new(Customer::tags).tag_suffix(" customer"),
            //#endregion forms/tags-input/6
        ])
    }
}

pub mod color {
    use crate::models::Customer;
    use halogen::Color;
    use halogen::form::{Form, TagsInput};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/tags-input/7
            TagsInput::new(Customer::tags).color(Color::Info),
            //#endregion forms/tags-input/7
        ])
    }
}

pub mod limits {
    use crate::models::Customer;
    use halogen::form::{Form, TagsInput};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/tags-input/limits
            TagsInput::new(Customer::tags).min_items(1).max_items(5),
            //#endregion forms/tags-input/limits
        ])
    }
}

pub mod tag_rules {
    use crate::models::Customer;
    use halogen::form::{Form, TagsInput};
    use laravel::validation::Rule;
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/tags-input/8
            TagsInput::new(Customer::tags)
                .tag_rules([Rule::alpha_dash(), Rule::max_length(20)]),
            //#endregion forms/tags-input/8
        ])
    }
}

pub mod processing {
    use crate::models::Customer;
    use halogen::form::{Form, TagsInput};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/tags-input/processing
            TagsInput::new(Customer::tags).max_items_for_processing(1_000),
            //#endregion forms/tags-input/processing
        ])
    }
}

pub mod reorderable {
    use crate::models::Customer;
    use halogen::form::{Form, TagsInput};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/tags-input/9
            TagsInput::new(Customer::tags).reorderable(),
            //#endregion forms/tags-input/9
        ])
    }
}

pub mod without_reordering_buttons {
    use crate::models::Customer;
    use halogen::form::{Form, TagsInput};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/tags-input/10
            TagsInput::new(Customer::tags)
                .reorderable()
                .without_reordering_buttons(),
            //#endregion forms/tags-input/10
        ])
    }
}

pub mod strip_characters {
    use crate::models::Customer;
    use halogen::form::{Form, TagsInput};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/tags-input/11
            TagsInput::new(Customer::tags).strip_characters(["#"]),
            //#endregion forms/tags-input/11
        ])
    }
}
