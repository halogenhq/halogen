//! The samples of docs/forms/textarea.md.

pub mod usage {
    //#region forms/text-input/textarea-1
    use halogen::form::{Form, Textarea};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((Textarea::new(Order::notes),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number),))
        }
    }
    //#endregion forms/text-input/textarea-1
}

pub mod rows {
    use halogen::form::{Form, Textarea};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/text-input/textarea-3
            Textarea::new(Order::notes).rows(5),
            //#endregion forms/text-input/textarea-3
        ))
    }
}

pub mod autosize {
    use halogen::form::{Form, Textarea};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/text-input/textarea-4
            Textarea::new(Order::notes).rows(2).autosize(),
            //#endregion forms/text-input/textarea-4
        ))
    }
}

pub mod cols {
    use halogen::form::{Form, Textarea};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/text-input/textarea-5
            Textarea::new(Order::notes).cols(40),
            //#endregion forms/text-input/textarea-5
        ))
    }
}

pub mod without_grammarly {
    //#region forms/text-input/textarea-6
    use halogen::form::{Form, Textarea};
    use serde::{Deserialize, Serialize};

    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct EmailTemplate {
        body: String,
    }

    pub fn form(form: Form<EmailTemplate>) -> Form<EmailTemplate> {
        form.components((Textarea::new(EmailTemplate::body)
            .rows(12)
            .without_grammarly(),))
    }
    //#endregion forms/text-input/textarea-6
}

pub mod trim {
    use halogen::form::{Form, Textarea};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/text-input/textarea-7
            Textarea::new(Order::notes).trim(),
            //#endregion forms/text-input/textarea-7
        ))
    }
}

pub mod without_trim {
    //#region forms/text-input/textarea-8
    use halogen::form::{Form, Textarea};
    use serde::{Deserialize, Serialize};

    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct GiftInput {
        card_message: String,
    }

    pub fn form(form: Form<GiftInput>) -> Form<GiftInput> {
        form.components((Textarea::new(GiftInput::card_message).without_trim(),))
    }
    //#endregion forms/text-input/textarea-8
}

pub mod strip_characters {
    use halogen::form::{Form, Textarea};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/text-input/textarea-9
            Textarea::new(Order::notes).strip_characters(["\u{200b}"]),
            //#endregion forms/text-input/textarea-9
        ))
    }
}

pub mod derive {
    //#region forms/text-input/textarea-10
    use halogen::form::{Derive, Form, Textarea};
    use serde::{Deserialize, Serialize};

    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct ListingInput {
        summary: String,
        search_snippet: String,
    }

    pub fn form(form: Form<ListingInput>) -> Form<ListingInput> {
        form.components((
            Textarea::new(ListingInput::summary),
            Textarea::new(ListingInput::search_snippet)
                .derive_from(ListingInput::summary, Derive::Trim),
        ))
    }
    //#endregion forms/text-input/textarea-10
}

pub mod default {
    //#region forms/text-input/textarea-11
    use halogen::form::{Form, Textarea};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components(
            (Textarea::new(Order::notes).default("Leave at the front desk."),),
        )
    }
    //#endregion forms/text-input/textarea-11
}

pub mod default_2 {
    use halogen::form::{Form, Textarea};

    use crate::models::{Order, User};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/text-input/textarea-12
            Textarea::new(Order::notes)
                .default_with(|user: &User| format!("Taken by {} by phone.", user.name)),
            //#endregion forms/text-input/textarea-12
        ))
    }
}
