//! The samples of docs/forms/tags-input.md.

pub mod key_value;

pub mod usage {
    //#region forms/tags-input/1
    use halogen::form::{Form, TagsInput, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::validation::Rule;

    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email).email().required().unique(),
                TextInput::new(Customer::country).required().max_length(100),
                TagsInput::new(Customer::tags)
                    .suggestions(["wholesale", "vip", "press"])
                    .tag_rules([Rule::alpha_dash(), Rule::max_length(20)])
                    .max_items(5),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).searchable(),))
        }
    }
    //#endregion forms/tags-input/1

    pub fn form(form: halogen::form::Form<Customer>) -> halogen::form::Form<Customer> {
        <CustomerResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod tagsinputseparated {
    use crate::models::Product;
    use halogen::form::*;
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/tags-input/3
            TagsInput::separated(Product::keywords, ",")
                .helper_text("Words shoppers search for, such as \"earbuds\"."),
            //#endregion forms/tags-input/3
        ))
    }
}

pub mod split_keys {
    use crate::models::Customer;
    use halogen::form::*;
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/tags-input/4
            TagsInput::new(Customer::tags).split_keys([SplitKey::Comma, SplitKey::Space]),
            //#endregion forms/tags-input/4
        ))
    }
}

pub mod tag_prefix {
    //#region forms/tags-input/5
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TagsInput::new(Customer::tags).tag_prefix("#"),))
    }
    //#endregion forms/tags-input/5
}

pub mod tag_suffix {
    //#region forms/tags-input/6
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TagsInput::new(Customer::tags).tag_suffix(" customer"),))
    }
    //#endregion forms/tags-input/6
}

pub mod color {
    //#region forms/tags-input/7
    use halogen::Color;
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TagsInput::new(Customer::tags)
            .tag_prefix("#")
            .color(Color::Info),))
    }
    //#endregion forms/tags-input/7
}

pub mod tag_rules {
    //#region forms/tags-input/8
    use halogen::form::*;
    use laravel::validation::Rule;

    use crate::models::Customer;

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TagsInput::new(Customer::tags)
            .tag_rules([Rule::alpha_dash(), Rule::max_length(20)]),))
    }
    //#endregion forms/tags-input/8
}

pub mod reorderable {
    //#region forms/tags-input/9
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TagsInput::new(Customer::tags).reorderable(),))
    }
    //#endregion forms/tags-input/9
}

pub mod reorderable_buttons {
    //#region forms/tags-input/10
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TagsInput::new(Customer::tags).reorderable_with_buttons(),))
    }
    //#endregion forms/tags-input/10
}

pub mod strip_characters {
    use crate::models::Customer;
    use halogen::form::*;
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/tags-input/11
            TagsInput::new(Customer::tags).strip_characters(["#"]),
            //#endregion forms/tags-input/11
        ))
    }
}
