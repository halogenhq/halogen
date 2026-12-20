//! The samples of docs/rust/forms/file-upload.md.

pub mod usage {
    //#region forms/file-upload/1
    use halogen::form::{
        Derive, FileUpload, Form, Hidden, PanelLayout, Section, Select, TextInput,
    };
    use halogen::table::{Table, TextColumn};

    use crate::models::{Category, Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required().max_length(255),
                TextInput::new(Product::slug)
                    .derive_from(Product::name, Derive::Slug)
                    .required()
                    .unique(),
                TextInput::new(Product::sku)
                    .label("SKU")
                    .required()
                    .max_length(32)
                    .unique(),
                TextInput::new(Product::price)
                    .prefix("$")
                    .required()
                    .min_value(0.0),
                Select::tree(Product::category_id, Category::name, Category::parent_id)
                    .required(),
                Section::new("Media").schema((
                    // The first photo is the cover on the store's pages.
                    FileUpload::new(Product::images)
                        .image()
                        .disk("public")
                        .directory("products")
                        .reorderable()
                        .max_files(8)
                        .panel_layout(PanelLayout::Grid),
                    FileUpload::new(Product::manual)
                        .disk("public")
                        .directory("manuals")
                        .accepted_file_types(["application/pdf"])
                        .max_size(20_480)
                        .store_file_names_in(Product::manual_name)
                        .downloadable(),
                    Hidden::new(Product::manual_name),
                )),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion forms/file-upload/1
}

pub mod visibility {
    use crate::models::Product;
    use halogen::form::{FileUpload, FileVisibility, Form};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/file-upload/3
            // The bucket serves the photos to the store, so the previews need no
            // signature.
            FileUpload::new(Product::images)
                .image()
                .disk("s3")
                .directory("products")
                .visibility(FileVisibility::Public),
            //#endregion forms/file-upload/3
        ))
    }
}

pub mod image_editor {
    use crate::models::Category;
    use halogen::form::{AspectRatio, FileUpload, Form, ImageDimensions};
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/file-upload/4
            // A shelf's banner fills the store's 16:9 header, 1,200 pixels wide or more.
            FileUpload::new(Category::image)
                .label("Banner")
                .disk("public")
                .directory("categories")
                .image_editor()
                .image_aspect_ratio(AspectRatio::new(16, 9))
                .image_dimensions(ImageDimensions::new().min_width(1200))
                .automatically_resize_to_width(2400),
            //#endregion forms/file-upload/4
        ))
    }
}

pub mod max_parallel_uploads {
    use crate::models::Product;
    use halogen::form::{FileUpload, Form};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/file-upload/5
            // New photos join the end, after the cover.
            FileUpload::new(Product::images)
                .image()
                .reorderable_with_buttons()
                .append_files()
                .max_parallel_uploads(2),
            //#endregion forms/file-upload/5
        ))
    }
}

pub mod file_name {
    use crate::models::Product;
    use halogen::form::{FileUpload, Form};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/file-upload/6
            // "Aria Headphones Manual.PDF" is stored as ".../aria-headphones-manual.pdf".
            FileUpload::new(Product::manual)
                .file_name_with(|name: &str| name.to_lowercase().replace(' ', "-")),
            //#endregion forms/file-upload/6
        ))
    }
}

pub mod files_of_a_deleted_record {
    use crate::models::Product;
    use halogen::form::{FileUpload, Form};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/file-upload/8
            // The confirmation emails of past orders link to the manual.
            FileUpload::new(Product::manual).without_deleting_files_with_record(),
            //#endregion forms/file-upload/8
        ))
    }
}
