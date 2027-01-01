//! The samples of docs/forms/rich-editor.md.

pub mod code_editor;
pub mod markdown_editor;

pub mod usage {
    //#region forms/rich-editor/1
    use halogen::form::{Form, RichEditor};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components([RichEditor::new(Product::description)])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([TextColumn::new(Product::name)])
        }
    }
    //#endregion forms/rich-editor/1
}

/// The options of a product's description.
pub mod options {
    use halogen::Icon;
    use halogen::form::*;

    use crate::models::Product;

    pub fn toolbar_buttons(form: Form<Product>) -> Form<Product> {
        form.components([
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
        ])
    }

    pub fn toolbar_button_groups(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/rich-editor/4
            RichEditor::new(Product::description).toolbar_buttons::<ToolbarItem>(&[
                &[RichEditorTool::Bold.into(), RichEditorTool::Italic.into()],
                &[
                    ToolbarButtonGroup::new(
                        "Heading",
                        [RichEditorTool::H2, RichEditorTool::H3],
                    )
                    .icon(Icon::Type)
                    .textual_buttons()
                    .into(),
                    ToolbarButtonGroup::new(
                        "Alignment",
                        [
                            RichEditorTool::AlignStart,
                            RichEditorTool::AlignCenter,
                            RichEditorTool::AlignEnd,
                        ],
                    )
                    .into(),
                ],
            ]),
            //#endregion forms/rich-editor/4
        ])
    }

    pub fn without_toolbar_buttons(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/rich-editor/5
            RichEditor::new(Product::description).without_toolbar_buttons(&[
                RichEditorTool::Subscript,
                RichEditorTool::Superscript,
            ]),
            //#endregion forms/rich-editor/5
        ])
    }

    pub fn without_sticky_toolbar(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/rich-editor/without-sticky-toolbar
            RichEditor::new(Product::description).without_sticky_toolbar(),
            //#endregion forms/rich-editor/without-sticky-toolbar
        ])
    }

    pub fn max_length(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/rich-editor/max-length
            RichEditor::new(Product::description)
                .max_length(300)
                .below_content(Slot::character_count()),
            //#endregion forms/rich-editor/max-length
        ])
    }

    pub fn floating_toolbars(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/rich-editor/6
            RichEditor::new(Product::description)
                .toolbar_buttons(&[
                    &[RichEditorTool::Bold, RichEditorTool::Italic],
                    &[RichEditorTool::Table],
                ])
                .floating_toolbars([(
                    RichEditorNode::Table,
                    &[
                        RichEditorTool::TableAddRowAfter,
                        RichEditorTool::TableDeleteRow,
                        RichEditorTool::TableToggleHeaderRow,
                    ][..],
                )]),
            //#endregion forms/rich-editor/6
        ])
    }

    pub fn text_colors(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/rich-editor/7
            RichEditor::new(Product::description)
                .toolbar_buttons(&[&[RichEditorTool::Bold, RichEditorTool::TextColor]])
                .text_colors([
                    TextColor::new("brand", "Brand", "#3654d5").dark("#9aaef5"),
                    TextColor::new("sale", "Sale", "#dc2626").dark("#f87171"),
                ]),
            //#endregion forms/rich-editor/7
        ])
    }

    pub fn max_height(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/rich-editor/8
            RichEditor::new(Product::description)
                .min_height("16rem")
                .max_height("40rem"),
            //#endregion forms/rich-editor/8
        ])
    }

    pub fn link_protocols(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/rich-editor/link-protocols
            RichEditor::new(Product::description).link_protocols(["sms"]),
            //#endregion forms/rich-editor/link-protocols
        ])
    }

    pub fn attachments(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/rich-editor/9
            RichEditor::new(Product::description)
                .file_attachments_disk("s3")
                .file_attachments_directory("products/descriptions")
                .file_attachments_visibility(FileVisibility::Public),
            //#endregion forms/rich-editor/9
        ])
    }

    pub fn attachment_limits(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/rich-editor/attachment-limits
            RichEditor::new(Product::description)
                .file_attachments_accepted_file_types(["image/jpeg", "image/png"])
                .file_attachments_max_size(4_096),
            //#endregion forms/rich-editor/attachment-limits
        ])
    }

    pub fn resizable_images(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/rich-editor/resizable-images
            RichEditor::new(Product::description).resizable_images(),
            //#endregion forms/rich-editor/resizable-images
        ])
    }

    pub fn kept_attachments(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/rich-editor/without-deleting-files
            RichEditor::new(Product::description).without_deleting_files_with_record(),
            //#endregion forms/rich-editor/without-deleting-files
        ])
    }

    pub fn collaborative(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/rich-editor/15
            RichEditor::new(Product::description).collaborative(),
            //#endregion forms/rich-editor/15
        ])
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
            Ok(form.components([Select::new(ProductCard::product_id)
                .label("Product")
                .options(active.into_iter().map(|product| (product.id, product.name)))
                .searchable()
                .required()]))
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

pub mod custom_block_toolbar {
    use halogen::form::*;

    use super::custom_block::ProductCard;
    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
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
        ])
    }
}

pub mod custom_block_entry {
    use halogen::entries::*;

    use super::custom_block::ProductCard;
    use crate::models::Product;

    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region forms/rich-editor/block-entry
            TextEntry::new(Product::description)
                .html()
                .custom_block::<ProductCard>(),
            //#endregion forms/rich-editor/block-entry
        ])
    }
}

pub mod custom_block_preview {
    use crate::models::Product;
    use halogen::form::*;
    use halogen::i18n::Label;
    use halogen::rich_content::CustomBlock;
    use laravel::view::{Html, data, view};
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
        async fn render(&self) -> laravel::Result<Html> {
            Ok(Default::default())
        }

        //#region forms/rich-editor/block-preview
        async fn preview(&self) -> laravel::Result<Html> {
            let product = Product::find(self.product_id).await?;
            let name = product.map(|product| product.name).unwrap_or_default();
            view("blocks.product-card-preview", data! { name => name }).render()
        }
        //#endregion forms/rich-editor/block-preview
    }
}

pub mod mentions {
    use halogen::form::*;
    use halogen::rich_content::Mentions;

    use crate::models::{Order, Product, ProductStatus};

    pub fn searched(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/rich-editor/12
            RichEditor::new(Order::notes).mentions(
                Mentions::new(Product::name)
                    .searchable_columns([Product::name, Product::sku]),
            ),
            //#endregion forms/rich-editor/12
        ])
    }

    pub fn narrowed(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/rich-editor/mentions-query
            RichEditor::new(Order::notes).mentions(Mentions::new(Product::name).scope(
                |products| products.filter(Product::status.eq(ProductStatus::Active)),
            )),
            //#endregion forms/rich-editor/mentions-query
        ])
    }
}

pub mod merge_tags {
    //#region forms/rich-editor/13
    use halogen::HasOptions;
    use halogen::form::{Form, RichEditor, RichEditorTool};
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
        pub message: String,
    }

    pub fn form(form: Form<OrderEmail>) -> Form<OrderEmail> {
        form.components([RichEditor::new(OrderEmail::message)
            .toolbar_buttons(&[
                &[
                    RichEditorTool::Bold,
                    RichEditorTool::Italic,
                    RichEditorTool::Link,
                ],
                &[RichEditorTool::MergeTags],
            ])
            .merge_tags(CustomerTag::options())])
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

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([RichEditor::new(Product::description).extension::<Callouts>()])
    }
    //#endregion forms/rich-editor/14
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

pub mod html_merge_tag {
    //#region forms/rich-editor/html-merge-tag
    use halogen::rich_content::{self, MergeTagValue};
    use laravel::view::Html;
    use serde::Deserialize;

    use crate::models::Order;

    #[derive(Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum OrderTag {
        OrderNumber,
        Items,
    }

    /// The email's message, with the order's `items` as a view renders them.
    pub fn message(text: &str, order: &Order, items: &Html) -> laravel::Result<Html> {
        rich_content::render(text)
            .merge_tags_with(|tag: OrderTag| match tag {
                OrderTag::OrderNumber => MergeTagValue::from(&order.number),
                OrderTag::Items => MergeTagValue::from(items.clone()),
            })
            .to_html_sync()
    }
    //#endregion forms/rich-editor/html-merge-tag
}

pub mod render_options {
    use halogen::form::{FileVisibility, TextColor};
    use halogen::rich_content;
    use laravel::view::Html;

    use super::custom_block::ProductCard;
    use super::extension::Callouts;
    use crate::models::Product;

    //#region forms/rich-editor/render-options
    /// The description's HTML, for the product's page on the store.
    pub async fn description(product: &Product) -> laravel::Result<Html> {
        rich_content::render(&product.description)
            .custom_block::<ProductCard>()
            .text_colors([TextColor::new("brand", "Brand", "#3654d5").dark("#9aaef5")])
            .link_protocols(["sms"])
            .extension::<Callouts>()
            .file_attachments_disk("s3")
            .file_attachments_visibility(FileVisibility::Public)
            .to_html()
            .await
    }
    //#endregion forms/rich-editor/render-options
}
