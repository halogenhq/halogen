//! The samples of docs/rust/forms/field-authorization.md.

pub mod let_only_some_users {
    //#region forms/field-authorization/1
    use halogen::form::{DateTimePicker, Form, TextInput, ToggleButtons};
    use halogen::table::{Table, TextColumn};
    use halogen::{HasColor, HasIcon, HasOptions};

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    /// Whether the user sets an order's status by hand, rather than with its actions.
    fn sets_status(user: &User) -> bool {
        user.is_admin()
    }

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number)
                    .prefix("#")
                    .required()
                    .max_length(20),
                ToggleButtons::new(Order::status)
                    .options(OrderStatus::options())
                    .colors(OrderStatus::colors())
                    .icons(OrderStatus::icons())
                    .default(OrderStatus::Pending)
                    .editable_for(sets_status),
                DateTimePicker::new(Order::shipped_at).visible_for(sets_status),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion forms/field-authorization/1
}

pub mod show_field_some_users {
    //#region forms/field-authorization/2
    use halogen::form::{DateTimePicker, Form};

    use crate::models::{Order, User};

    fn sets_status(user: &User) -> bool {
        user.is_admin()
    }

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components(
            (DateTimePicker::new(Order::shipped_at).visible_for(sets_status),),
        )
    }
    //#endregion forms/field-authorization/2
}

pub mod hide_group_fields_some {
    //#region forms/field-authorization/3
    use halogen::HasOptions;
    use halogen::form::{DateTimePicker, Form, Section, ToggleButtons};

    use crate::models::{Order, OrderStatus, User};

    fn sets_status(user: &User) -> bool {
        user.is_admin()
    }

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Section::new("Status").visible_for(sets_status).schema((
            ToggleButtons::new(Order::status)
                .options(OrderStatus::options())
                .default(OrderStatus::Pending),
            DateTimePicker::new(Order::shipped_at),
        )),))
    }
    //#endregion forms/field-authorization/3
}

pub mod set_value_user_never {
    //#region forms/field-authorization/4
    use halogen::form::{Form, Hidden};

    use crate::models::{Order, User};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Hidden::fill_on_create(Order::placed_at, |_: &User| {
            laravel::now().timestamp()
        }),))
    }
    //#endregion forms/field-authorization/4
}

pub mod lock_form {
    //#region forms/field-authorization/5
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).prefix("#").required(),))
        }

        /// A delivered order stays as the customer received it.
        async fn form_locked(order: &Order, _user: &User) -> Option<String> {
            (order.status == OrderStatus::Delivered)
                .then(|| "This order has been delivered, so it can't change.".to_owned())
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion forms/field-authorization/5
}
