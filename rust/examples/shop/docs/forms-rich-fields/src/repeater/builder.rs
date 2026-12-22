//! The samples of docs/forms/builder.md.

pub mod usage {
    //#region forms/repeater/builder-1
    use halogen::form::*;

    use crate::models::{
        BannerBlock, Category, PageBlock, Product, ProductBlock, TextBlock,
    };

    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components((Builder::new(Category::page)
            .block(PageBlock::banner, banner_fields)
            .block(PageBlock::text, text_fields)
            .block(PageBlock::product, product_fields),))
    }

    pub fn banner_fields(banner: Form<BannerBlock>) -> Form<BannerBlock> {
        banner.components((
            TextInput::new(BannerBlock::heading).required(),
            TextInput::new(BannerBlock::subheading),
            FileUpload::new(BannerBlock::image).image().disk("public"),
        ))
    }

    pub fn text_fields(text: Form<TextBlock>) -> Form<TextBlock> {
        text.components((MarkdownEditor::new(TextBlock::content).required(),))
    }

    pub fn product_fields(product: Form<ProductBlock>) -> Form<ProductBlock> {
        product.components((
            Select::relationship(ProductBlock::product_id, Product::name)
                .label("Product")
                .required(),
            TextInput::new(ProductBlock::note),
        ))
    }
    //#endregion forms/repeater/builder-1
}

pub mod usage_2 {
    //#region forms/repeater/builder-2
    use serde::{Deserialize, Serialize};

    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
    pub struct BannerBlock {
        pub heading: String,
        #[serde(default)]
        pub subheading: Option<String>,
        /// The path of the banner's picture on the `public` disk.
        #[serde(default)]
        pub image: Option<String>,
    }

    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
    pub struct TextBlock {
        pub content: String,
    }

    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
    pub struct ProductBlock {
        pub product_id: i64,
        #[serde(default)]
        pub note: Option<String>,
    }

    /// The blocks a category's page on the store is built from, in order.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Blocks)]
    #[serde(tag = "type", content = "data", rename_all = "snake_case")]
    pub enum PageBlock {
        Banner(BannerBlock),
        Text(TextBlock),
        Product(ProductBlock),
    }
    //#endregion forms/repeater/builder-2
}

/// The options of a builder, over the fields of the blocks above.
pub mod options {
    use halogen::Icon;
    use halogen::form::*;
    use halogen::schema::Alignment;

    use super::usage::{banner_fields, product_fields, text_fields};
    use crate::models::{Category, PageBlock};

    pub fn columns(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/repeater/builder-columns
            Builder::new(Category::page)
                .block(PageBlock::text, text_fields)
                .block(PageBlock::product, |product| {
                    product_fields(product).columns(2)
                }),
            //#endregion forms/repeater/builder-columns
        ))
    }

    pub fn labels(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/repeater/builder-labels
            Builder::new(Category::page)
                .block(PageBlock::banner.icon(Icon::Image), banner_fields)
                .block(PageBlock::text.icon(Icon::Type), text_fields)
                .block(
                    PageBlock::product
                        .label("Featured product")
                        .icon(Icon::Package),
                    product_fields,
                )
                .block_icons(),
            //#endregion forms/repeater/builder-labels
        ))
    }

    pub fn without_block_numbers(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/repeater/builder-numbers
            Builder::new(Category::page)
                .block(PageBlock::text, text_fields)
                .block(
                    PageBlock::product.label("Product that the team recommends"),
                    product_fields,
                )
                .without_block_numbers()
                .without_block_label_truncation(),
            //#endregion forms/repeater/builder-numbers
        ))
    }

    pub fn previews(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/repeater/builder-previews
            Builder::new(Category::page)
                .block(PageBlock::text, text_fields)
                .block(PageBlock::product, product_fields)
                .block_previews(),
            //#endregion forms/repeater/builder-previews
        ))
    }

    pub fn picker(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/repeater/builder-5
            Builder::new(Category::page)
                .block(PageBlock::banner.icon(Icon::Image), banner_fields)
                .block(PageBlock::text.icon(Icon::Type), text_fields)
                .block(PageBlock::product.icon(Icon::Package), product_fields)
                .block_picker_columns(2)
                .block_picker_width(Width::Large),
            //#endregion forms/repeater/builder-5
        ))
    }

    pub fn groups(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/repeater/builder-groups
            Builder::new(Category::page)
                .block(PageBlock::banner.group("Content"), banner_fields)
                .block(PageBlock::text.group("Content"), text_fields)
                .block(PageBlock::product.group("Catalog"), product_fields),
            //#endregion forms/repeater/builder-groups
        ))
    }

    pub fn searchable(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/repeater/builder-searchable
            Builder::new(Category::page)
                .block(PageBlock::banner, banner_fields)
                .block(PageBlock::text, text_fields)
                .block(PageBlock::product, product_fields)
                .searchable(),
            //#endregion forms/repeater/builder-searchable
        ))
    }

    pub fn counts(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/repeater/builder-counts
            Builder::new(Category::page)
                .block(PageBlock::banner.max_items(1), banner_fields)
                .block(PageBlock::text, text_fields)
                .block(PageBlock::product, product_fields)
                .min_items(1)
                .max_items(20),
            //#endregion forms/repeater/builder-counts
        ))
    }

    pub fn processing(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/repeater/builder-processing
            Builder::new(Category::page)
                .block(PageBlock::text, text_fields)
                .block(PageBlock::product, product_fields)
                .max_items_for_processing(1_000),
            //#endregion forms/repeater/builder-processing
        ))
    }

    pub fn adding(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/repeater/builder-adding
            Builder::new(Category::page)
                .block(PageBlock::text, text_fields)
                .block(PageBlock::product, product_fields)
                .add_action_label("Add a block")
                .add_action_alignment(Alignment::Center)
                .add_between(),
            //#endregion forms/repeater/builder-adding
        ))
    }

    pub fn item_actions(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/repeater/builder-actions
            Builder::new(Category::page)
                .block(PageBlock::text, text_fields)
                .block(PageBlock::product, product_fields)
                .cloneable()
                .reorderable_with_buttons()
                .requires_delete_confirmation(),
            //#endregion forms/repeater/builder-actions
        ))
    }

    pub fn collapsed(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/repeater/builder-collapsed
            Builder::new(Category::page)
                .block(PageBlock::text, text_fields)
                .block(PageBlock::product, product_fields)
                .collapsed(),
            //#endregion forms/repeater/builder-collapsed
        ))
    }

    pub fn fixed(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/repeater/builder-fixed
            Builder::new(Category::page)
                .block(PageBlock::text, text_fields)
                .block(PageBlock::product, product_fields)
                .without_adding()
                .without_deleting()
                .without_reordering(),
            //#endregion forms/repeater/builder-fixed
        ))
    }
}
