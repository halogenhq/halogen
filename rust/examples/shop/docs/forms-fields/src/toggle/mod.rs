//! The samples of docs/forms/toggle.md.

pub mod checkbox;

pub mod usage {
    //#region forms/toggle/1
    use halogen::form::{Form, Toggle};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components([Toggle::new(Product::featured)
                .helper_text("Shown on the store's home page.")])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([TextColumn::new(Product::name)])
        }
    }
    //#endregion forms/toggle/1
}

pub mod default {
    use crate::models::Product;
    use halogen::form::{Form, Toggle};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/toggle/3
            Toggle::new(Product::featured).default(true),
            //#endregion forms/toggle/3
        ])
    }
}

pub mod default_2 {
    use crate::models::{Product, User};
    use halogen::form::{Form, Toggle};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/toggle/4
            // An admin's new product goes on the home page unless they say otherwise.
            Toggle::new(Product::featured)
                .default_with(async |user: &User| Ok(user.is_admin())),
            //#endregion forms/toggle/4
        ])
    }
}

pub mod off_icon {
    use crate::models::Product;
    use halogen::Icon;
    use halogen::form::{Form, Toggle};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/toggle/5
            Toggle::new(Product::featured)
                .on_icon(Icon::Star)
                .off_icon(Icon::StarOff),
            //#endregion forms/toggle/5
        ])
    }
}

pub mod off_color {
    use crate::models::Product;
    use halogen::Color;
    use halogen::form::{Form, Toggle};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/toggle/6
            Toggle::new(Product::featured)
                .on_color(Color::Success)
                .off_color(Color::Danger),
            //#endregion forms/toggle/6
        ])
    }
}

pub mod without_inline {
    use crate::models::Product;
    use halogen::form::{Form, Toggle};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/toggle/7
            Toggle::new(Product::featured).without_inline(),
            //#endregion forms/toggle/7
        ])
    }
}

pub mod accepted {
    use crate::models::Order;
    use halogen::form::{Form, Toggle};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/toggle/accepted
            // The gift desk wraps every order that it takes.
            Toggle::new(Order::gift_wrap).accepted(),
            //#endregion forms/toggle/accepted
        ])
    }
}

pub mod declined {
    use crate::models::Product;
    use halogen::form::{Form, Toggle};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/toggle/declined
            // A product goes on the home page once its photos are in.
            Toggle::new(Product::featured).declined(),
            //#endregion forms/toggle/declined
        ])
    }
}
