//! The samples of docs/forms/relationship-select.md.

pub mod morph_to_select;
pub mod tree_selects;

pub mod usage {
    //#region forms/relationship-select/1
    use halogen::form::{Form, Select};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((Select::relationship(Order::customer_id, Customer::name)
                .label("Customer")
                .required(),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number),))
        }
    }
    //#endregion forms/relationship-select/1
}

pub mod default {
    use crate::models::{Category, Product};
    use halogen::form::{Form, Select};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/relationship-select/default
            // The key of Audio, which most of the shop's products belong to.
            Select::relationship(Product::category_id, Category::name)
                .label("Category")
                .required()
                .default(1),
            //#endregion forms/relationship-select/default
        ))
    }
}

pub mod selectbelongs_many {
    use crate::models::{Product, Tag};
    use halogen::form::{Form, Select};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/relationship-select/4
            Select::belongs_to_many(Product::tags, Tag::name),
            //#endregion forms/relationship-select/4
        ))
    }
}

pub mod max_items {
    use crate::models::{Product, Tag};
    use halogen::form::{Form, Select};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/relationship-select/max-items
            Select::belongs_to_many(Product::tags, Tag::name)
                .min_items(1)
                .max_items(10),
            //#endregion forms/relationship-select/max-items
        ))
    }
}

pub mod selecttree {
    use crate::models::{Category, Product};
    use halogen::form::{Form, Select};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/relationship-select/5
            Select::tree(Product::category_id, Category::name, Category::parent_id)
                .label("Category")
                .required(),
            //#endregion forms/relationship-select/5
        ))
    }
}

pub mod query {
    use crate::models::{Customer, Order, User};
    use halogen::form::{Form, Select};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/relationship-select/6
            // The phone line serves Canada, so its orders go to Canadian customers.
            Select::relationship(Order::customer_id, Customer::name)
                .required()
                .query_with(|query, _user: &User| {
                    query.filter(Customer::country.eq("Canada"))
                }),
            //#endregion forms/relationship-select/6
        ))
    }
}

pub mod searchable_columns {
    use crate::models::{Customer, Order};
    use halogen::form::{Form, Select};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/relationship-select/7
            Select::relationship(Order::customer_id, Customer::name)
                .required()
                .searchable_columns([Customer::name, Customer::email]),
            //#endregion forms/relationship-select/7
        ))
    }
}

pub mod preload {
    use crate::models::{Customer, Order};
    use halogen::form::{Form, Select};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/relationship-select/preload
            Select::relationship(Order::customer_id, Customer::name)
                .required()
                .preload(),
            //#endregion forms/relationship-select/preload
        ))
    }
}

pub mod options_limit {
    use crate::models::{Customer, Order};
    use halogen::form::{Form, Select};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/relationship-select/options-limit
            Select::relationship(Order::customer_id, Customer::name)
                .required()
                .options_limit(20),
            //#endregion forms/relationship-select/options-limit
        ))
    }
}

pub mod option_label {
    use crate::models::{Customer, Order};
    use halogen::form::{Form, Select};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/relationship-select/8
            Select::relationship(Order::customer_id, Customer::name)
                .label("Customer")
                .required()
                .option_label_with(|customer: &Customer| {
                    format!("{} ({})", customer.name, customer.email)
                }),
            //#endregion forms/relationship-select/8
        ))
    }
}

pub mod option_description {
    use crate::models::{Customer, Order};
    use halogen::form::{Form, Select};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/relationship-select/9
            Select::relationship(Order::customer_id, Customer::name)
                .label("Customer")
                .required()
                .option_description_with(|customer: &Customer| {
                    Some(customer.email.clone())
                }),
            //#endregion forms/relationship-select/9
        ))
    }
}

pub mod option_image {
    use crate::models::{Category, Product};
    use halogen::form::{Form, Select};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/relationship-select/10
            Select::relationship(Product::category_id, Category::name)
                .label("Category")
                .required()
                .option_image_with(|category: &Category| {
                    category
                        .image
                        .as_ref()
                        .map(|path| format!("/storage/{path}"))
                }),
            //#endregion forms/relationship-select/10
        ))
    }
}

pub mod ignore_record {
    use crate::models::Category;
    use halogen::form::{Form, Select};
    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/relationship-select/11
            Select::tree(Category::parent_id, Category::name, Category::parent_id)
                .label("Parent")
                .ignore_record(),
            //#endregion forms/relationship-select/11
        ))
    }
}

pub mod create_option_form {
    use crate::models::{Product, Tag};
    use halogen::form::{Form, Select};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/relationship-select/12
            Select::belongs_to_many(Product::tags, Tag::name).create_option_form(),
            //#endregion forms/relationship-select/12
        ))
    }
}

pub mod create_option_form_2 {
    use crate::models::{Customer, Order};
    use halogen::form::{Form, Select, TextInput};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/relationship-select/13
            // A caller gives a name, an email and a country, and the phone comes later.
            Select::relationship(Order::customer_id, Customer::name)
                .required()
                .create_option_form_with(|form: Form<Customer>| {
                    form.components((
                        TextInput::new(Customer::name).required().max_length(255),
                        TextInput::new(Customer::email).email().required().unique(),
                        TextInput::new(Customer::country).required().max_length(100),
                    ))
                }),
            //#endregion forms/relationship-select/13
        ))
    }
}

pub mod edit_option_form {
    use crate::models::{Customer, Order, OrderPolicy};
    use halogen::form::{Form, Select};
    use halogen::table::{Table, TextColumn};

    // A resource's form alone opens option forms.
    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                //#region forms/relationship-select/14
                Select::relationship(Order::customer_id, Customer::name)
                    .label("Customer")
                    .required()
                    .create_option_form()
                    .edit_option_form(),
                //#endregion forms/relationship-select/14
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number),))
        }
    }
}

pub mod table_select {
    use crate::models::{Customer, CustomerPolicy, Order, OrderPolicy};
    use halogen::form::{Form, Select, TextInput};
    use halogen::table::{Table, TextColumn};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((TextInput::new(Customer::name).required(),))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).searchable(),))
        }
    }

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                //#region forms/relationship-select/15
                Select::relationship(Order::customer_id, Customer::name)
                    .label("Customer")
                    .required()
                    .table_select::<CustomerResource>(),
                //#endregion forms/relationship-select/15
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number),))
        }
    }
}
