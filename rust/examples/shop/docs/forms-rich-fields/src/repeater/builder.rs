//! The samples of docs/forms/repeater.md.

pub mod usage {
    //#region forms/repeater/builder-1
    use halogen::Icon;
    use halogen::form::{
        Builder, FileUpload, Form, MarkdownEditor, Select, TextInput, Textarea,
    };
    use halogen::table::{Table, TextColumn};

    use crate::models::{
        BannerBlock, Category, CategoryPolicy, PageBlock, Product, ProductBlock,
        TextBlock,
    };

    #[halogen::resource(
        model = Category,
        policy = CategoryPolicy,
        record_title_attribute = Category::name
    )]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components((
                TextInput::new(Category::name).required().max_length(255),
                TextInput::new(Category::slug).required().unique(),
                Builder::new(Category::page)
                    // A page opens with one banner at most.
                    .block(PageBlock::banner.icon(Icon::Image).max_items(1), |banner| {
                        banner.components((
                            TextInput::new(BannerBlock::heading)
                                .required()
                                .max_length(80),
                            Textarea::new(BannerBlock::subheading)
                                .rows(2)
                                .max_length(200),
                            FileUpload::new(BannerBlock::image)
                                .image()
                                .disk("public")
                                .directory("categories"),
                        ))
                    })
                    .block(PageBlock::text.icon(Icon::Type), |text| {
                        text.components((MarkdownEditor::new(TextBlock::content)
                            .hidden_label()
                            .required(),))
                    })
                    .block(PageBlock::product.icon(Icon::Package), |card| {
                        card.components((
                            Select::relationship(ProductBlock::product_id, Product::name)
                                .label("Product")
                                .searchable()
                                .required(),
                            TextInput::new(ProductBlock::note).max_length(80),
                        ))
                    })
                    .block_icons()
                    .add_action_label("Add a block")
                    .add_between()
                    .max_items(20)
                    .collapsible()
                    .column_span_full(),
            ))
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table.columns((TextColumn::new(Category::name).searchable(),))
        }
    }
    //#endregion forms/repeater/builder-1

    pub fn form(form: halogen::form::Form<Category>) -> halogen::form::Form<Category> {
        <CategoryResource as halogen::ResourceHooks>::form(form)
    }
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

pub mod block_picker_width {
    //#region forms/repeater/builder-5
    use halogen::form::*;

    use crate::models::{
        BannerBlock, Category, PageBlock, Product, ProductBlock, TextBlock,
    };

    fn form(form: Form<Category>) -> Form<Category> {
        form.components((Builder::new(Category::page)
            .block(PageBlock::banner, |banner| {
                banner.components((TextInput::new(BannerBlock::heading).required(),))
            })
            .block(PageBlock::text, |text| {
                text.components((MarkdownEditor::new(TextBlock::content).required(),))
            })
            .block(PageBlock::product, |product| {
                product.components((Select::relationship(
                    ProductBlock::product_id,
                    Product::name,
                ),))
            })
            .add_action_label("Add a block")
            .block_picker_columns(2)
            .block_picker_width(Width::Large),))
    }
    //#endregion forms/repeater/builder-5
}
