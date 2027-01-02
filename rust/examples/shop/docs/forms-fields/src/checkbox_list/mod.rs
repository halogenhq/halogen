//! The samples of docs/forms/checkbox-list.md.

pub mod radio;
pub mod toggle_buttons;

pub mod options_1 {
    //#region forms/checkbox-list/3
    use halogen::form::{CheckboxList, Form};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy, Newsletter};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components([CheckboxList::new(Customer::newsletters).options([
                (Newsletter::NewArrivals, "What's new this week"),
                (Newsletter::Offers, "Sales and coupons"),
            ])])
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns([TextColumn::new(Customer::name)])
        }
    }
    //#endregion forms/checkbox-list/3
}

pub mod option_groups {
    use crate::models::{Customer, Newsletter};
    use halogen::form::{CheckboxList, Form};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/checkbox-list/option-groups
            CheckboxList::new(Customer::newsletters).option_groups([
                (
                    "Products",
                    vec![
                        (Newsletter::NewArrivals, "New arrivals"),
                        (Newsletter::BackInStock, "Back in stock"),
                    ],
                ),
                ("Savings", vec![(Newsletter::Offers, "Offers")]),
            ]),
            //#endregion forms/checkbox-list/option-groups
        ])
    }
}

pub mod enum_options {
    use crate::models::Customer;
    use halogen::form::{CheckboxList, Form};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/checkbox-list/4
            CheckboxList::new(Customer::newsletters).enum_options(),
            //#endregion forms/checkbox-list/4
        ])
    }
}

pub mod dependent {
    use crate::models::{Customer, Newsletter};
    //#region forms/checkbox-list/dependent
    use halogen::form::{CheckboxList, Form, Select};

    // The coupons are for orders that ship in the United States.
    async fn newsletters(
        country: String,
    ) -> laravel::Result<Vec<(Newsletter, &'static str)>> {
        let mut newsletters = vec![
            (Newsletter::NewArrivals, "New arrivals"),
            (Newsletter::BackInStock, "Back in stock"),
        ];
        if country == "United States" {
            newsletters.push((Newsletter::Offers, "Offers"));
        }
        Ok(newsletters)
    }

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            Select::new(Customer::country)
                .options([("Canada", "Canada"), ("United States", "United States")]),
            CheckboxList::new(Customer::newsletters)
                .options_with(Customer::country, newsletters),
        ))
    }
    //#endregion forms/checkbox-list/dependent
}

pub mod default {
    use crate::models::{Customer, Newsletter};
    use halogen::form::{CheckboxList, Form};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/checkbox-list/5
            CheckboxList::new(Customer::newsletters)
                .enum_options()
                .default([Newsletter::NewArrivals, Newsletter::BackInStock]),
            //#endregion forms/checkbox-list/5
        ])
    }
}

pub mod default_with {
    use crate::models::{Customer, Newsletter, User};
    use halogen::form::{CheckboxList, Form};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/checkbox-list/default-with
            // The staff sign a customer up for the new arrivals at the counter.
            CheckboxList::new(Customer::newsletters)
                .enum_options()
                .default_with(async |user: &User| {
                    Ok(if user.is_admin() {
                        vec![]
                    } else {
                        vec![Newsletter::NewArrivals]
                    })
                }),
            //#endregion forms/checkbox-list/default-with
        ])
    }
}

pub mod descriptions {
    use crate::models::{Customer, Newsletter};
    use halogen::HasDescription;
    use halogen::form::{CheckboxList, Form};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/checkbox-list/6
            CheckboxList::new(Customer::newsletters)
                .enum_options()
                .descriptions(Newsletter::descriptions()),
            //#endregion forms/checkbox-list/6
        ])
    }
}

pub mod cards {
    use crate::models::{Customer, Newsletter};
    use halogen::HasDescription;
    use halogen::form::{CheckboxList, Form};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/checkbox-list/cards
            CheckboxList::new(Customer::newsletters)
                .enum_options()
                .descriptions(Newsletter::descriptions())
                .cards()
                .enum_icons(),
            //#endregion forms/checkbox-list/cards
        ])
    }
}

pub mod disabled_options {
    use crate::models::Customer;
    use halogen::form::{CheckboxList, Form};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/checkbox-list/7
            // Back-in-stock emails follow a customer's wishlist, which the store sets up.
            CheckboxList::new(Customer::newsletters)
                .enum_options()
                .disabled_options_with(|newsletter, _| newsletter == "back_in_stock"),
            //#endregion forms/checkbox-list/7
        ])
    }
}

pub mod min_items {
    use crate::models::Customer;
    use halogen::form::{CheckboxList, Form};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/checkbox-list/min-items
            CheckboxList::new(Customer::newsletters)
                .enum_options()
                .min_items(2),
            //#endregion forms/checkbox-list/min-items
        ])
    }
}

pub mod max_items {
    use crate::models::Customer;
    use halogen::form::{CheckboxList, Form};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/checkbox-list/8
            CheckboxList::new(Customer::newsletters)
                .enum_options()
                .max_items(2),
            //#endregion forms/checkbox-list/8
        ])
    }
}

pub mod max_items_for_processing {
    use crate::models::Customer;
    use halogen::form::{CheckboxList, Form};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/checkbox-list/max-items-for-processing
            CheckboxList::new(Customer::newsletters)
                .enum_options()
                .max_items_for_processing(1000),
            //#endregion forms/checkbox-list/max-items-for-processing
        ])
    }
}

pub mod bulk_toggleable {
    use crate::models::Customer;
    use halogen::form::{CheckboxList, Form};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/checkbox-list/bulk-toggleable
            CheckboxList::new(Customer::newsletters)
                .enum_options()
                .bulk_toggleable(),
            //#endregion forms/checkbox-list/bulk-toggleable
        ])
    }
}

pub mod two_columns {
    use crate::models::Customer;
    use halogen::form::{CheckboxList, Form};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/checkbox-list/columns
            CheckboxList::new(Customer::newsletters)
                .enum_options()
                .columns(2),
            //#endregion forms/checkbox-list/columns
        ])
    }
}

pub mod grid_direction {
    use crate::models::Customer;
    use halogen::form::{CheckboxList, Form, GridDirection};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/checkbox-list/grid-direction
            CheckboxList::new(Customer::newsletters)
                .enum_options()
                .columns(2)
                .grid_direction(GridDirection::Column),
            //#endregion forms/checkbox-list/grid-direction
        ])
    }
}

pub mod columns {
    use crate::models::Customer;
    use halogen::form::{CheckboxList, ContainerSize, Form, Responsive};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/checkbox-list/9
            CheckboxList::new(Customer::newsletters)
                .enum_options()
                .columns(Responsive::new(1).from(ContainerSize::Md, 3)),
            //#endregion forms/checkbox-list/9
        ])
    }
}

pub mod checkboxlistbelongs_many {
    use crate::models::{Product, Tag};
    use halogen::form::{CheckboxList, Form};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/checkbox-list/10
            CheckboxList::belongs_to_many(Product::tags, Tag::name)
                .columns(3)
                .searchable(),
            //#endregion forms/checkbox-list/10
        ])
    }
}

pub mod related {
    //#region forms/checkbox-list/related
    use halogen::form::{
        Change, CheckboxList, Form, Offer, Read, RelatedOption, RelatedOptions,
        RelatedValue, Save, TextInput,
    };

    use crate::models::{Product, Tag, User};

    /// A product's tags by slug, which its `product_tag` rows hold. Only an admin adds
    /// the On sale tag.
    pub struct TagSlugs;

    impl RelatedValue<Product> for TagSlugs {
        type Value = Vec<String>;

        const OPTIONS: bool = true;

        async fn load(
            &self,
            products: &[&Product],
            _read: &Read,
        ) -> laravel::Result<Vec<Vec<String>>> {
            let mut slugs = Vec::with_capacity(products.len());
            for product in products {
                let tags = product.tags().query().get().await?;
                slugs.push(tags.into_iter().map(|tag| tag.slug).collect());
            }
            Ok(slugs)
        }

        async fn options(
            &self,
            _product: Option<&Product>,
            offer: &Offer<'_>,
        ) -> laravel::Result<RelatedOptions> {
            let admin = offer.user::<User>().is_some_and(User::is_admin);
            let tags = Tag::query().order_by(Tag::name.asc()).get().await?;
            let options = tags.into_iter().map(|tag| {
                let option = RelatedOption::new(&tag.slug, tag.name);
                if tag.slug == "sale" && !admin {
                    option
                        .description("Only an admin adds this tag.")
                        .disabled()
                } else {
                    option
                }
            });
            Ok(RelatedOptions::new().options(options))
        }

        async fn save(
            &self,
            product: &Product,
            slugs: Vec<String>,
            _save: &Save<'_>,
        ) -> laravel::Result<Option<Change>> {
            let tags = Tag::query().filter(Tag::slug.is_in(slugs)).get().await?;
            let keys: Vec<i64> = tags.iter().map(|tag| tag.id).collect();
            product.tags().sync(keys).await?;
            Ok(None)
        }
    }

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required(),
            CheckboxList::related("tag_slugs", TagSlugs)
                .columns(3)
                .searchable(),
        ))
    }
    //#endregion forms/checkbox-list/related
}
