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
            form.components((TagsInput::new(Customer::tags),))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name),))
        }
    }
    //#endregion forms/tags-input/1
}

pub mod tagsinputseparated {
    use crate::models::Product;
    use halogen::form::{Form, TagsInput};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/tags-input/3
            TagsInput::separated(Product::keywords, ",")
                .helper_text("Words shoppers search for, such as \"earbuds\"."),
            //#endregion forms/tags-input/3
        ))
    }
}

pub mod suggestions {
    use crate::models::Customer;
    use halogen::form::{Form, TagsInput};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/tags-input/suggestions
            TagsInput::new(Customer::tags).suggestions(["wholesale", "vip", "press"]),
            //#endregion forms/tags-input/suggestions
        ))
    }
}

pub mod default {
    use crate::models::Customer;
    use halogen::form::{Form, TagsInput};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/tags-input/default
            TagsInput::new(Customer::tags).default(["wholesale"]),
            //#endregion forms/tags-input/default
        ))
    }
}

pub mod split_keys {
    use crate::models::Customer;
    use halogen::form::{Form, SplitKey, TagsInput};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/tags-input/4
            TagsInput::new(Customer::tags).split_keys([SplitKey::Comma, SplitKey::Space]),
            //#endregion forms/tags-input/4
        ))
    }
}

pub mod tag_prefix {
    use crate::models::Customer;
    use halogen::form::{Form, TagsInput};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/tags-input/5
            TagsInput::new(Customer::tags).tag_prefix("#"),
            //#endregion forms/tags-input/5
        ))
    }
}

pub mod tag_suffix {
    use crate::models::Customer;
    use halogen::form::{Form, TagsInput};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/tags-input/6
            TagsInput::new(Customer::tags).tag_suffix(" customer"),
            //#endregion forms/tags-input/6
        ))
    }
}

pub mod color {
    use crate::models::Customer;
    use halogen::Color;
    use halogen::form::{Form, TagsInput};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/tags-input/7
            TagsInput::new(Customer::tags).color(Color::Info),
            //#endregion forms/tags-input/7
        ))
    }
}

pub mod limits {
    use crate::models::Customer;
    use halogen::form::{Form, TagsInput};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/tags-input/limits
            TagsInput::new(Customer::tags).min_items(1).max_items(5),
            //#endregion forms/tags-input/limits
        ))
    }
}

pub mod tag_rules {
    use crate::models::Customer;
    use halogen::form::{Form, TagsInput};
    use laravel::validation::Rule;
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/tags-input/8
            TagsInput::new(Customer::tags)
                .tag_rules([Rule::alpha_dash(), Rule::max_length(20)]),
            //#endregion forms/tags-input/8
        ))
    }
}

pub mod processing {
    use crate::models::Customer;
    use halogen::form::{Form, TagsInput};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/tags-input/processing
            TagsInput::new(Customer::tags).max_items_for_processing(1_000),
            //#endregion forms/tags-input/processing
        ))
    }
}

pub mod reorderable {
    use crate::models::Customer;
    use halogen::form::{Form, TagsInput};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/tags-input/9
            TagsInput::new(Customer::tags).reorderable(),
            //#endregion forms/tags-input/9
        ))
    }
}

pub mod reorderable_buttons {
    use crate::models::Customer;
    use halogen::form::{Form, TagsInput};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/tags-input/10
            TagsInput::new(Customer::tags).reorderable_with_buttons(),
            //#endregion forms/tags-input/10
        ))
    }
}

pub mod strip_characters {
    use crate::models::Customer;
    use halogen::form::{Form, TagsInput};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/tags-input/11
            TagsInput::new(Customer::tags).strip_characters(["#"]),
            //#endregion forms/tags-input/11
        ))
    }
}
