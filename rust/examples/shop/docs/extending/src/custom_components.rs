//! The samples of docs/customization/custom-components.md.

pub mod bind_field_column {
    //#region extending/custom-components/5
    use halogen::custom::CustomField;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::admin::components::{StockStepper, StockStepperProps};
    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required().max_length(255),
                StockStepper::new(Product::stock, StockStepperProps { step: 10 })
                    .label("Stock")
                    .required()
                    .live_on_blur(),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([TextColumn::new(Product::name).searchable()])
        }
    }
    //#endregion extending/custom-components/5
}

pub mod register_asset_module {
    use halogen::{AssetModule, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region extending/custom-components/7
            .asset_module(
                AssetModule::new(React, "/build/halogen-extensions/extensions.js")
                    .components(["StockStepper"]),
            )
        //#endregion extending/custom-components/7
    }
}

pub mod add_column_2 {
    //#region extending/custom-components/9
    use halogen::custom::CustomColumn;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Alignment, Table, TextColumn};

    use crate::admin::components::{LEVELS, StockLevel};
    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::name).required()])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                TextColumn::new(Product::name).searchable(),
                StockLevel::new(Product::stock, LEVELS)
                    .label("Stock")
                    .sortable()
                    .alignment(Alignment::End)
                    .description(Product::sku)
                    .tooltip_with(|product: &Product| {
                        Some(format!("{} units on the shelf", product.stock))
                    }),
            ))
        }
    }
    //#endregion extending/custom-components/9
}

pub mod add_entry {
    //#region extending/custom-components/10
    use halogen::custom::CustomEntry;
    use halogen::entries::{Infolist, TextEntry};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::admin::components::{LEVELS, StockLevelEntry};
    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::name).required()])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([TextColumn::new(Product::name).searchable()])
        }

        fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
            infolist.components((
                TextEntry::new(Product::name),
                StockLevelEntry::new(Product::stock, LEVELS).label("Stock"),
            ))
        }
    }
    //#endregion extending/custom-components/10
}

pub mod add_filter {
    //#region extending/custom-components/11
    use halogen::Input;
    use halogen::custom::CustomFilter;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Indicator, Table, TextColumn};
    use laravel::db::Builder;
    use serde::{Deserialize, Serialize};

    use crate::models::{Product, ProductPolicy, User};

    /// The stock a slider of two thumbs keeps, in units.
    #[derive(Input, Serialize, Deserialize)]
    pub struct StockBounds {
        pub min: i32,
        pub max: i32,
    }

    /// What the slider receives besides the filter's props.
    #[derive(Serialize)]
    pub struct StockSliderProps {
        /// The slider's end, the most units a shelf holds.
        pub most: i32,
    }

    pub struct StockSlider;

    impl CustomFilter for StockSlider {
        const COMPONENT: &'static str = "StockSlider";
        type Props = StockSliderProps;
        type Value = StockBounds;
    }

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::name).required()])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table
                .columns([TextColumn::new(Product::name).searchable()])
                .filters([StockSlider::new("stock", StockSliderProps { most: 100 })
                    .label("Stock")
                    .query_with(
                        |query: Builder<Product>, _user: &User, bounds: &StockBounds| {
                            query
                                .filter(Product::stock.ge(bounds.min))
                                .filter(Product::stock.le(bounds.max))
                        },
                    )
                    .indicators_with(|bounds: &StockBounds| {
                        let label = format!("{} to {} units", bounds.min, bounds.max);
                        vec![Indicator::new(label).removable()]
                    })])
        }
    }
    //#endregion extending/custom-components/11
}

pub mod add_layout {
    //#region extending/custom-components/13
    use halogen::custom::CustomLayout;
    use halogen::form::{Form, Operation, TextInput};
    use halogen::table::{Table, TextColumn};
    use serde::Serialize;

    use crate::models::{Product, ProductPolicy};

    /// What the shelf tag receives besides its slots.
    #[derive(Serialize)]
    pub struct ShelfTagProps {
        /// The currency the tag prints its prices in.
        pub currency: &'static str,
    }

    /// A card shaped as the tag on the shop's shelves, around the product's prices.
    pub struct ShelfTag;

    impl CustomLayout for ShelfTag {
        const COMPONENT: &'static str = "ShelfTag";
        type Props = ShelfTagProps;
    }

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required(),
                ShelfTag::new(ShelfTagProps { currency: "USD" })
                    .column_span(1)
                    .hidden_on(Operation::View)
                    .schema((
                        TextInput::new(Product::price).required().prefix("$"),
                        TextInput::new(Product::sale_price).prefix("$"),
                    )),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([TextColumn::new(Product::name).searchable()])
        }
    }
    //#endregion extending/custom-components/13
}

pub mod default_value {
    //#region extending/custom-components/default
    use halogen::custom::CustomField;
    use halogen::form::{Form, TextInput};

    use crate::admin::components::{StockStepper, StockStepperProps};
    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required(),
            StockStepper::new(Product::stock, StockStepperProps { step: 10 }).default(20),
        ))
    }
    //#endregion extending/custom-components/default
}

pub mod user_props {
    //#region extending/custom-components/user-props
    use halogen::custom::CustomField;
    use halogen::form::{Form, TextInput};

    use crate::admin::components::{StockStepper, StockStepperProps};
    use crate::models::{Product, User};

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required(),
            StockStepper::new(Product::stock, StockStepperProps { step: 10 }).props_with(
                async || {
                    let user = halogen::user::<User>().await?;
                    let step = if user.is_admin() { 50 } else { 10 };
                    Ok(StockStepperProps { step })
                },
            ),
        ))
    }
    //#endregion extending/custom-components/user-props
}

pub mod show_related_value {
    //#region extending/custom-components/related-columns
    use halogen::entries::{Infolist, TextEntry};
    use halogen::table::{Table, TextColumn};

    use crate::admin::plugins::ReorderPoints;
    use crate::models::{Product, ProductPolicy};

    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name),
            TextColumn::related("reorder_below", ReorderPoints)
                .label("Reorder below")
                .placeholder("Default")
                .visible_for(ProductPolicy::create),
        ))
    }

    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            TextEntry::new(Product::name),
            TextEntry::related::<ReorderPoints>("reorder_below")
                .label("Reorder below")
                .placeholder("Default")
                .visible_for(ProductPolicy::create),
        ))
    }
    //#endregion extending/custom-components/related-columns
}

pub mod draw_related_value {
    //#region extending/custom-components/related-custom-columns
    use halogen::custom::{CustomColumn, CustomEntry};
    use halogen::entries::{Infolist, TextEntry};
    use halogen::table::{Table, TextColumn};

    use crate::admin::plugins::ReorderPoints;
    use crate::models::{Product, ProductPolicy};

    pub struct ReorderMark;

    impl CustomColumn for ReorderMark {
        const COMPONENT: &'static str = "ReorderMark";
        type Props = ();
        type Value = i32;
    }

    pub struct ReorderMarkEntry;

    impl CustomEntry for ReorderMarkEntry {
        const COMPONENT: &'static str = "ReorderMarkEntry";
        type Props = ();
        type Value = i32;
    }

    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name),
            ReorderMark::related("reorder_below", (), ReorderPoints)
                .visible_for(ProductPolicy::create),
        ))
    }

    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            TextEntry::new(Product::name),
            ReorderMarkEntry::related::<ReorderPoints, _>("reorder_below", ())
                .visible_for(ProductPolicy::create),
        ))
    }
    //#endregion extending/custom-components/related-custom-columns
}

pub mod related_tags {
    use halogen::custom::CustomField;
    use halogen::form::{
        Change, Check, Form, Read, RelatedOption, RelatedValue, Save, TextInput,
    };
    use halogen::import::split_list;
    use laravel::validation::InvalidInput;
    use serde_json::Value;

    use crate::models::{Product, Tag};

    pub struct TagPicker;

    impl CustomField for TagPicker {
        const COMPONENT: &'static str = "TagPicker";
        type Props = ();
        type Value = Vec<String>;
    }

    /// A product's tags by slug, which its `product_tag` rows hold.
    pub struct TagSlugs {
        pub limit: usize,
    }

    impl RelatedValue<Product> for TagSlugs {
        type Value = Vec<String>;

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

        //#region extending/custom-components/related-check
        async fn check(
            &self,
            _product: Option<&Product>,
            slugs: &Vec<String>,
            check: &Check<'_>,
        ) -> laravel::Result<()> {
            let mut invalid = InvalidInput::new();
            if slugs.len() > self.limit {
                let message = format!("Choose up to {} tags.", self.limit);
                invalid.add(check.field(), message);
            }
            let known = Tag::query()
                .filter(Tag::slug.is_in(slugs.clone()))
                .get()
                .await?;
            for (place, slug) in slugs.iter().enumerate() {
                if !known.iter().any(|tag| tag.slug == *slug) {
                    let item = format!("{}.{place}", check.field());
                    invalid.add(item, "This tag doesn't exist.");
                }
            }
            if invalid.is_empty() {
                Ok(())
            } else {
                Err(invalid.into())
            }
        }
        //#endregion extending/custom-components/related-check

        //#region extending/custom-components/related-version
        fn version(&self, slugs: &Vec<String>) -> Value {
            let mut slugs = slugs.clone();
            slugs.sort();
            slugs.into()
        }
        //#endregion extending/custom-components/related-version

        //#region extending/custom-components/related-problems
        fn problems(&self) -> Vec<String> {
            if self.limit == 0 {
                vec!["the tag limit is 0, so nobody could add a tag".into()]
            } else {
                Vec::new()
            }
        }
        //#endregion extending/custom-components/related-problems

        //#region extending/custom-components/related-search
        const SEARCHES: bool = true;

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
            Ok(tags
                .into_iter()
                .map(|tag| RelatedOption::new(tag.slug, tag.name))
                .collect())
        }

        async fn labels(
            &self,
            slugs: &[String],
            _read: &Read,
        ) -> laravel::Result<Vec<RelatedOption>> {
            let tags = Tag::query()
                .filter(Tag::slug.is_in(slugs.to_vec()))
                .get()
                .await?;
            Ok(tags
                .into_iter()
                .map(|tag| RelatedOption::new(tag.slug, tag.name))
                .collect())
        }
        //#endregion extending/custom-components/related-search

        //#region extending/custom-components/related-save
        async fn save(
            &self,
            product: &Product,
            slugs: Vec<String>,
            save: &Save<'_>,
        ) -> laravel::Result<Option<Change>> {
            let before = product.tags().query().get().await?;
            let after = Tag::query().filter(Tag::slug.is_in(slugs)).get().await?;
            let keys: Vec<i64> = after.iter().map(|tag| tag.id).collect();
            product.tags().sync(keys).await?;

            let (before, after) = (names(before), names(after));
            if save.created() || before == after {
                return Ok(None);
            }
            Ok(Some(Change::new(before, after)?))
        }
        //#endregion extending/custom-components/related-save

        //#region extending/custom-components/related-replicate
        async fn replicate(
            &self,
            source: &Product,
            copy: &Product,
            _save: &Save<'_>,
        ) -> laravel::Result<()> {
            let tags = source.tags().query().get().await?;
            let keys: Vec<i64> = tags.iter().map(|tag| tag.id).collect();
            copy.tags().sync(keys).await?;
            Ok(())
        }
        //#endregion extending/custom-components/related-replicate

        //#region extending/custom-components/related-import
        const IMPORTS: bool = true;

        async fn import(
            &self,
            cell: &str,
            _check: &Check<'_>,
        ) -> laravel::Result<Vec<String>> {
            Ok(split_list(cell, ","))
        }
        //#endregion extending/custom-components/related-import
    }

    fn names(tags: Vec<Tag>) -> Vec<String> {
        let mut names: Vec<String> = tags.into_iter().map(|tag| tag.name).collect();
        names.sort();
        names
    }

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required(),
            TagPicker::related("tag_slugs", (), TagSlugs { limit: 5 }),
        ))
    }
}

pub mod related_files {
    use halogen::custom::CustomField;
    use halogen::form::{
        Change, Check, FileRules, Form, Read, RelatedValue, Save, TextInput,
    };
    use laravel::storage;
    use laravel::validation::InvalidInput;

    use crate::models::Product;

    pub struct CertificatesInput;

    impl CustomField for CertificatesInput {
        const COMPONENT: &'static str = "CertificatesInput";
        type Props = ();
        type Value = Vec<String>;
    }

    //#region extending/custom-components/related-upload-field
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required(),
            CertificatesInput::related("certificates", (), Certificates).uploads(
                FileRules::new()
                    .accepted_file_types(["application/pdf"])
                    .max_size(5_120),
            ),
        ))
    }
    //#endregion extending/custom-components/related-upload-field

    //#region extending/custom-components/related-uploads
    /// The safety certificates that the team adds to a product.
    pub struct Certificates;

    impl RelatedValue<Product> for Certificates {
        type Value = Vec<String>;

        async fn load(
            &self,
            products: &[&Product],
            _read: &Read,
        ) -> laravel::Result<Vec<Vec<String>>> {
            Ok(vec![Vec::new(); products.len()])
        }

        async fn check(
            &self,
            _product: Option<&Product>,
            tokens: &Vec<String>,
            check: &Check<'_>,
        ) -> laravel::Result<()> {
            for (place, token) in tokens.iter().enumerate() {
                if check.upload(token).await?.is_none() {
                    let item = format!("{}.{place}", check.field());
                    return Err(InvalidInput::new()
                        .with(item, "Upload this file again.")
                        .into());
                }
            }
            Ok(())
        }

        async fn save(
            &self,
            product: &Product,
            tokens: Vec<String>,
            save: &Save<'_>,
        ) -> laravel::Result<Option<Change>> {
            let mut names = Vec::new();
            for token in tokens {
                let upload = save.upload(&token).await?;
                let name = laravel::str::random(40);
                let path = format!("certificates/{}/{name}.pdf", product.id);
                let disk = storage::disk("local")?;
                let (undo_disk, undo_path) = (disk.clone(), path.clone());
                save.on_rollback(async move {
                    if let Err(error) = undo_disk.delete(&undo_path).await {
                        laravel::report(error);
                    }
                });
                disk.write_stream(&path, upload.read().await?.stream)
                    .await?;
                names.push(upload.name().to_owned());
            }
            if names.is_empty() {
                return Ok(None);
            }
            Change::new(None::<String>, names).map(Some)
        }
    }
    //#endregion extending/custom-components/related-uploads
}

pub mod action_uploads {
    //#region extending/custom-components/action-upload
    use halogen::custom::CustomField;
    use halogen::form::{FileRules, Upload};
    use halogen::{Action, ActionDefinition, ActionResult, Input};
    use laravel::auth::Access;
    use laravel::storage;
    use serde::{Deserialize, Serialize};

    use crate::models::{Order, OrderPolicy, User};

    /// The box that the customer signs in.
    pub struct SignatureBox;

    impl CustomField for SignatureBox {
        const COMPONENT: &'static str = "SignatureBox";
        type Props = ();
        type Value = String;
    }

    #[derive(Input, Serialize, Deserialize)]
    pub struct SignInput {
        pub signature: String,
    }

    #[derive(Action)]
    pub struct SignForDelivery;

    impl Action for SignForDelivery {
        type Model = Order;
        type User = User;
        type Input = SignInput;

        fn definition(
            definition: ActionDefinition<Order, SignInput>,
        ) -> ActionDefinition<Order, SignInput> {
            definition.schema([SignatureBox::new(SignInput::signature, ())
                .uploads(FileRules::new().image().max_size(512))
                .required()])
        }

        async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
            Ok(OrderPolicy::ship(user, order))
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            input: SignInput,
        ) -> laravel::Result<ActionResult> {
            let signature = Upload::take(&input.signature).await?;
            let path = format!("signatures/{}.png", order.id);
            storage::disk("local")?
                .write_stream(&path, signature.read().await?.stream)
                .await?;
            Ok(ActionResult::success("Delivery signed."))
        }
    }
    //#endregion extending/custom-components/action-upload
}
