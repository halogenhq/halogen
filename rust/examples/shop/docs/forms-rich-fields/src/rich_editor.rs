//! The samples of docs/forms/rich-editor.md.

pub mod code_editor;
pub mod markdown_editor;

pub mod usage {
    //#region forms/rich-editor/1
    use halogen::form::{Form, Money, RichEditor, RichEditorTool, Select, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Category, Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            use RichEditorTool::*;

            form.components((
                TextInput::new(Product::name).required().max_length(255),
                TextInput::new(Product::slug).required().unique(),
                TextInput::new(Product::sku)
                    .required()
                    .max_length(32)
                    .unique(),
                TextInput::new(Product::price).required().mask(Money {
                    thousands: ',',
                    decimal: '.',
                    precision: 2,
                }),
                Select::relationship(Product::category_id, Category::name).required(),
                RichEditor::new(Product::description)
                    .toolbar_buttons(&[
                        &[Bold, Italic, Link],
                        &[H2, H3, BulletList, OrderedList],
                        &[Undo, Redo],
                    ])
                    .column_span_full(),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion forms/rich-editor/1

    pub fn form(form: halogen::form::Form<Product>) -> halogen::form::Form<Product> {
        <ProductResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod toolbar_buttons {
    use crate::models::Product;
    use halogen::form::*;
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/rich-editor/3
            RichEditor::new(Product::description).toolbar_buttons(&[
                &[
                    RichEditorTool::Bold,
                    RichEditorTool::Italic,
                    RichEditorTool::Link,
                ],
                &[RichEditorTool::BulletList, RichEditorTool::OrderedList],
            ]),
            //#endregion forms/rich-editor/3
        ))
    }
}

pub mod toolbarbuttongroup {
    use crate::models::Product;
    use halogen::form::*;
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/rich-editor/4
            RichEditor::new(Product::description).toolbar_buttons::<ToolbarItem>(&[
                &[RichEditorTool::Bold.into(), RichEditorTool::Italic.into()],
                &[ToolbarButtonGroup::new(
                    "Heading",
                    [RichEditorTool::H2, RichEditorTool::H3],
                )
                .textual_buttons()
                .into()],
            ]),
            //#endregion forms/rich-editor/4
        ))
    }
}

pub mod without_toolbar_buttons {
    use crate::models::Product;
    use halogen::form::*;
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/rich-editor/5
            RichEditor::new(Product::description).without_toolbar_buttons(&[
                RichEditorTool::Subscript,
                RichEditorTool::Superscript,
            ]),
            //#endregion forms/rich-editor/5
        ))
    }
}

pub mod floating_toolbars {
    use crate::models::Product;
    use halogen::form::*;
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/rich-editor/6
            RichEditor::new(Product::description).floating_toolbars([(
                RichEditorNode::Table,
                &[
                    RichEditorTool::TableAddRowAfter,
                    RichEditorTool::TableDeleteRow,
                    RichEditorTool::TableToggleHeaderRow,
                ][..],
            )]),
            //#endregion forms/rich-editor/6
        ))
    }
}

pub mod text_colors {
    use crate::models::Product;
    use halogen::form::*;
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/rich-editor/7
            RichEditor::new(Product::description)
                .toolbar_buttons(&[&[RichEditorTool::Bold, RichEditorTool::TextColor]])
                .text_colors([
                    TextColor::new("brand", "Brand", "#3654d5").dark("#9aaef5"),
                    TextColor::new("sale", "Sale", "#dc2626").dark("#f87171"),
                ]),
            //#endregion forms/rich-editor/7
        ))
    }
}

pub mod max_height {
    use crate::models::Product;
    use halogen::form::*;
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/rich-editor/8
            RichEditor::new(Product::description)
                .min_height("16rem")
                .max_height("40rem"),
            //#endregion forms/rich-editor/8
        ))
    }
}

pub mod images {
    use crate::models::Product;
    use halogen::form::*;
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/rich-editor/9
            RichEditor::new(Product::description)
                .file_attachments_disk("public")
                .file_attachments_directory("products/descriptions")
                .file_attachments_visibility(FileVisibility::Public)
                .file_attachments_accepted_file_types([
                    "image/jpeg",
                    "image/png",
                    "image/webp",
                ])
                .file_attachments_max_size(4_096)
                .resizable_images(),
            //#endregion forms/rich-editor/9
        ))
    }
}

pub mod custom_block {
    //#region forms/rich-editor/10
    use halogen::Icon;
    use halogen::form::{Form, Select};
    use halogen::i18n::Label;
    use halogen::rich_content::CustomBlock;
    use laravel::view::{Html, data, view};
    use serde::{Deserialize, Serialize};

    use crate::models::{Product, ProductStatus};

    /// A card that suggests another product of the catalog.
    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct ProductCard {
        pub product_id: i64,
    }

    impl CustomBlock for ProductCard {
        const ID: &'static str = "product-card";

        fn label() -> Label {
            "Product card".into()
        }

        fn icon() -> Option<Icon> {
            Some(Icon::Package)
        }

        async fn form(form: Form<Self>) -> laravel::Result<Form<Self>> {
            let active = Product::query()
                .filter(Product::status.eq(ProductStatus::Active))
                .order_by(Product::name.asc())
                .get()
                .await?;
            Ok(form.components((Select::new(ProductCard::product_id)
                .label("Product")
                .options(active.into_iter().map(|product| (product.id, product.name)))
                .searchable()
                .required(),)))
        }

        /// Nothing once the product is deleted.
        async fn render(&self) -> laravel::Result<Html> {
            let Some(product) = Product::find(self.product_id).await? else {
                return Ok(Html::default());
            };
            view(
                "blocks.product-card",
                data! { name => product.name, price => product.price.to_string() },
            )
            .render()
        }
    }
    //#endregion forms/rich-editor/10
}

pub mod custom_block_2 {
    use crate::models::Product;
    use halogen::form::*;
    use halogen::i18n::Label;
    use halogen::rich_content::CustomBlock;
    #[derive(halogen::Input, serde::Serialize, serde::Deserialize)]
    pub struct ProductCard {
        pub product_id: i64,
    }
    impl CustomBlock for ProductCard {
        const ID: &'static str = "product-card";

        fn label() -> Label {
            "Product card".into()
        }

        async fn form(form: Form<Self>) -> laravel::Result<Form<Self>> {
            Ok(form)
        }
        async fn render(&self) -> laravel::Result<laravel::view::Html> {
            Ok(Default::default())
        }
    }
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/rich-editor/11
            RichEditor::new(Product::description)
                .toolbar_buttons(&[
                    &[
                        RichEditorTool::Bold,
                        RichEditorTool::Italic,
                        RichEditorTool::Link,
                    ],
                    &[RichEditorTool::CustomBlocks],
                ])
                .custom_block::<ProductCard>(),
            //#endregion forms/rich-editor/11
        ))
    }
}

pub mod mentions {
    //#region forms/rich-editor/12
    use halogen::form::*;
    use halogen::rich_content::Mentions;

    use crate::models::{Order, Product};

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((RichEditor::new(Order::notes).mentions(
            Mentions::new(Product::name)
                .searchable_columns([Product::name, Product::sku]),
        ),))
    }
    //#endregion forms/rich-editor/12
}

pub mod merge_tags {
    //#region forms/rich-editor/13
    use halogen::HasOptions;
    use halogen::form::{Form, RichEditor, RichEditorTool, TextInput};
    use serde::{Deserialize, Serialize};

    /// What the shop fills in for each customer an email goes to.
    #[derive(
        Clone, Copy, Serialize, Deserialize, halogen::HasLabel, halogen::HasOptions,
    )]
    #[serde(rename_all = "snake_case")]
    pub enum CustomerTag {
        FirstName,
        OrderNumber,
    }

    /// An email to the customer of an order, written in the panel.
    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct OrderEmail {
        pub subject: String,
        pub message: String,
    }

    pub fn form(form: Form<OrderEmail>) -> Form<OrderEmail> {
        form.components((
            TextInput::new(OrderEmail::subject)
                .required()
                .max_length(150),
            RichEditor::new(OrderEmail::message)
                .toolbar_buttons(&[
                    &[
                        RichEditorTool::Bold,
                        RichEditorTool::Italic,
                        RichEditorTool::Link,
                    ],
                    &[RichEditorTool::MergeTags],
                ])
                .merge_tags(CustomerTag::options()),
        ))
    }
    //#endregion forms/rich-editor/13
}

pub mod extension {
    //#region forms/rich-editor/14
    use halogen::form::*;

    use crate::models::Product;

    /// Boxed notes in a description, such as "Ships in two weeks".
    pub struct Callouts;

    impl RichEditorExtension for Callouts {
        const NAME: &'static str = "callouts";
        const ELEMENTS: &'static [(&'static str, &'static [&'static str])] =
            &[("aside", &["data-tone"])];
        const NODES: &'static [(&'static str, &'static [&'static str])] =
            &[("callout", &["tone"])];
    }
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((RichEditor::new(Product::description).extension::<Callouts>(),))
    }
    //#endregion forms/rich-editor/14
}

pub mod collaborative {
    use crate::models::Product;
    use halogen::form::*;
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/rich-editor/15
            RichEditor::new(Product::description).collaborative(),
            //#endregion forms/rich-editor/15
        ))
    }
}

pub mod rich_contentrender {
    //#region forms/rich-editor/16
    use halogen::rich_content;
    use laravel::view::Html;
    use serde::Deserialize;

    use crate::models::{Customer, Order};

    #[derive(Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum CustomerTag {
        FirstName,
        OrderNumber,
    }

    /// The email's message for `customer`, with their name and order number filled in.
    async fn message(
        text: &str,
        customer: &Customer,
        order: &Order,
    ) -> laravel::Result<Html> {
        let first_name = customer
            .name
            .split(' ')
            .next()
            .unwrap_or_default()
            .to_owned();
        rich_content::render(text)
            .merge_tags_with(move |tag: CustomerTag| match tag {
                CustomerTag::FirstName => first_name.clone(),
                CustomerTag::OrderNumber => order.number.clone(),
            })
            .to_html()
            .await
    }
    //#endregion forms/rich-editor/16
}
