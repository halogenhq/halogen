//! The samples of docs/forms/relationship-select.md.

#[expect(
    clippy::large_enum_variant,
    reason = "a morph's variants hold the models themselves"
)]
pub mod banner_model {
    //#region forms/relationship-select/morph-to-select-banner-model
    use laravel::model::{MorphTo, MorphType, model, morph};

    use crate::models::{Category, Product};

    /// What a banner on the store's home page opens.
    #[morph]
    pub enum BannerTarget {
        Product(Product),
        Category(Category),
    }

    #[model]
    pub struct Banner {
        pub id: i64,
        pub heading: String,
        pub target_type: MorphType<BannerTarget>,
        pub target_id: i64,

        #[morph_to]
        pub target: MorphTo<BannerTarget>,
    }
    //#endregion forms/relationship-select/morph-to-select-banner-model
}

pub mod banner_form {
    use halogen::form::{Form, MorphToSelect, MorphToSelectType};

    use super::banner_model::Banner;
    use crate::models::{Category, Product};

    pub fn form(form: Form<Banner>) -> Form<Banner> {
        form.components([
            //#region forms/relationship-select/morph-to-select-banner-form
            MorphToSelect::new(
                Banner::target_type,
                Banner::target_id,
                (
                    MorphToSelectType::new(Product::name),
                    MorphToSelectType::new(Category::name),
                ),
            )
            .label("Opens"),
            //#endregion forms/relationship-select/morph-to-select-banner-form
        ])
    }
}

pub mod notes {
    use halogen::form::{Form, MorphToSelect, MorphToSelectType};

    use super::banner_model::Banner;
    use crate::models::{Category, Product};

    pub fn form(form: Form<Banner>) -> Form<Banner> {
        form.components([
            //#region forms/relationship-select/morph-to-select-notes
            MorphToSelect::new(
                Banner::target_type,
                Banner::target_id,
                (
                    MorphToSelectType::new(Product::name),
                    MorphToSelectType::new(Category::name),
                ),
            )
            .label("Opens")
            .hint("Home page")
            .helper_text("Customers land here when they click the banner."),
            //#endregion forms/relationship-select/morph-to-select-notes
        ])
    }
}

pub mod active_products {
    use halogen::form::{Form, MorphToSelect, MorphToSelectType};

    use super::banner_model::Banner;
    use crate::models::{Product, ProductStatus};

    pub fn form(form: Form<Banner>) -> Form<Banner> {
        form.components([MorphToSelect::new(
            Banner::target_type,
            Banner::target_id,
            (
                //#region forms/relationship-select/morph-to-select-active-products
                MorphToSelectType::new(Product::name)
                    .label("Catalog product")
                    .scope(|products| {
                        products.filter(Product::status.eq(ProductStatus::Active))
                    })
                    .searchable_columns([Product::name, Product::sku])
                    .option_description_with(|product| Some(product.sku.clone())),
                //#endregion forms/relationship-select/morph-to-select-active-products
            ),
        )])
    }
}

pub mod type_modals {
    use halogen::form::{Form, MorphToSelect, MorphToSelectType};

    use super::banner_model::Banner;
    use crate::models::{Category, Product};

    pub fn form(form: Form<Banner>) -> Form<Banner> {
        form.components([MorphToSelect::new(
            Banner::target_type,
            Banner::target_id,
            (
                //#region forms/relationship-select/morph-to-select-type-modals
                MorphToSelectType::new(Product::name).table_select(),
                MorphToSelectType::new(Category::name)
                    .create_option_form()
                    .edit_option_form(),
                //#endregion forms/relationship-select/morph-to-select-type-modals
            ),
        )])
    }
}

pub mod carousel_model {
    use laravel::db::Json;
    use laravel::model::{MorphType, model};
    use serde::{Deserialize, Serialize};

    use super::banner_model::BannerTarget;

    //#region forms/relationship-select/morph-to-select-carousel-model
    /// A slide of the home page's carousel, which opens a product or a category.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
    pub struct Slide {
        pub heading: String,
        pub target_type: MorphType<BannerTarget>,
        pub target_id: i64,
    }

    #[model]
    pub struct Carousel {
        pub id: i64,
        pub slides: Json<Vec<Slide>>,
    }
    //#endregion forms/relationship-select/morph-to-select-carousel-model
}

pub mod carousel_form {
    use halogen::form::{Form, MorphToSelect, MorphToSelectType, Repeater, TextInput};

    use super::carousel_model::{Carousel, Slide};
    use crate::models::{Category, Product};

    pub fn form(form: Form<Carousel>) -> Form<Carousel> {
        //#region forms/relationship-select/morph-to-select-carousel-form
        form.components([Repeater::new(Carousel::slides).schema(|slide| {
            slide.components((
                TextInput::new(Slide::heading).required().max_length(80),
                MorphToSelect::new(
                    Slide::target_type,
                    Slide::target_id,
                    (
                        MorphToSelectType::new(Product::name),
                        MorphToSelectType::new(Category::name),
                    ),
                ),
            ))
        })])
        //#endregion forms/relationship-select/morph-to-select-carousel-form
    }
}
