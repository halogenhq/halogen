//! The samples of docs/forms/file-upload.md.

pub mod usage {
    //#region forms/file-upload/1
    use halogen::form::{FileUpload, Form};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components([FileUpload::new(Product::manual)])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([TextColumn::new(Product::name)])
        }
    }
    //#endregion forms/file-upload/1
}

pub mod list {
    use crate::models::Product;
    use halogen::form::{FileUpload, Form};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/file-upload/list
            FileUpload::new(Product::images),
            //#endregion forms/file-upload/list
        ])
    }
}

pub mod disk {
    use crate::models::Product;
    use halogen::form::{FileUpload, Form};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/file-upload/disk
            FileUpload::new(Product::images)
                .disk("public")
                .directory("products"),
            //#endregion forms/file-upload/disk
        ])
    }
}

pub mod visibility {
    use crate::models::Product;
    use halogen::form::{FileUpload, FileVisibility, Form};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/file-upload/3
            FileUpload::new(Product::images)
                .disk("s3")
                .directory("products")
                .visibility(FileVisibility::Public),
            //#endregion forms/file-upload/3
        ])
    }
}

pub mod types {
    use crate::models::Product;
    use halogen::form::{FileUpload, Form};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/file-upload/types
            FileUpload::new(Product::manual).accepted_file_types(["application/pdf"]),
            //#endregion forms/file-upload/types
        ])
    }
}

pub mod sizes {
    use crate::models::Product;
    use halogen::form::{FileUpload, Form};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/file-upload/sizes
            FileUpload::new(Product::manual)
                .min_size(10)
                .max_size(20_480),
            //#endregion forms/file-upload/sizes
        ])
    }
}

pub mod count {
    use crate::models::Product;
    use halogen::form::{FileUpload, Form};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/file-upload/count
            FileUpload::new(Product::images).min_files(1).max_files(8),
            //#endregion forms/file-upload/count
        ])
    }
}

pub mod image {
    use crate::models::Product;
    use halogen::form::{FileUpload, Form};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/file-upload/image
            FileUpload::new(Product::images).image(),
            //#endregion forms/file-upload/image
        ])
    }
}

pub mod avatar {
    use crate::models::Category;
    use halogen::form::{FileUpload, Form};
    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components([
            //#region forms/file-upload/avatar
            FileUpload::new(Category::image).avatar(),
            //#endregion forms/file-upload/avatar
        ])
    }
}

pub mod image_dimensions {
    use crate::models::Category;
    use halogen::form::{AspectRatio, FileUpload, Form, ImageDimensions};
    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components([
            //#region forms/file-upload/4
            FileUpload::new(Category::image)
                .image()
                .image_aspect_ratio(AspectRatio::new(16, 9))
                .image_dimensions(ImageDimensions::new().min_width(1200)),
            //#endregion forms/file-upload/4
        ])
    }
}

pub mod image_bounds {
    use crate::models::Category;
    use halogen::form::{FileUpload, Form, ImageDimensions};
    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components([
            //#region forms/file-upload/image-dimensions
            FileUpload::new(Category::image).image().image_dimensions(
                ImageDimensions::new()
                    .min_width(800)
                    .max_width(4000)
                    .min_height(800)
                    .max_height(4000),
            ),
            //#endregion forms/file-upload/image-dimensions
        ])
    }
}

pub mod image_editor {
    use crate::models::Category;
    use halogen::form::{FileUpload, Form};
    fn form(form: Form<Category>) -> Form<Category> {
        form.components([
            //#region forms/file-upload/image-editor
            FileUpload::new(Category::image).image_editor(),
            //#endregion forms/file-upload/image-editor
        ])
    }
}

pub mod editor_ratios {
    use crate::models::Category;
    use halogen::form::{AspectRatio, FileUpload, Form};
    fn form(form: Form<Category>) -> Form<Category> {
        form.components([
            //#region forms/file-upload/editor-ratios
            FileUpload::new(Category::image).image_editor_aspect_ratios([
                AspectRatio::new(16, 9),
                AspectRatio::SQUARE,
            ]),
            //#endregion forms/file-upload/editor-ratios
        ])
    }
}

pub mod circle_cropper {
    use crate::models::Category;
    use halogen::form::{FileUpload, Form};
    fn form(form: Form<Category>) -> Form<Category> {
        form.components([
            //#region forms/file-upload/circle-cropper
            FileUpload::new(Category::image).circle_cropper(),
            //#endregion forms/file-upload/circle-cropper
        ])
    }
}

pub mod crop_and_resize {
    use crate::models::Category;
    use halogen::form::{AspectRatio, FileUpload, Form};
    fn form(form: Form<Category>) -> Form<Category> {
        form.components([
            //#region forms/file-upload/crop-and-resize
            FileUpload::new(Category::image)
                .image()
                .automatically_crop_to(AspectRatio::new(16, 9))
                .automatically_resize_to_width(2400),
            //#endregion forms/file-upload/crop-and-resize
        ])
    }
}

pub mod reorderable {
    use crate::models::Product;
    use halogen::form::{FileUpload, Form};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/file-upload/reorderable
            FileUpload::new(Product::images).reorderable(),
            //#endregion forms/file-upload/reorderable
        ])
    }
}

pub mod without_reordering_buttons {
    use crate::models::Product;
    use halogen::form::{FileUpload, Form};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/file-upload/5
            FileUpload::new(Product::images)
                .reorderable()
                .without_reordering_buttons(),
            //#endregion forms/file-upload/5
        ])
    }
}

pub mod append_files {
    use crate::models::Product;
    use halogen::form::{FileUpload, Form};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/file-upload/append-files
            FileUpload::new(Product::images).append_files(),
            //#endregion forms/file-upload/append-files
        ])
    }
}

pub mod max_parallel_uploads {
    use crate::models::Product;
    use halogen::form::{FileUpload, Form};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/file-upload/parallel
            FileUpload::new(Product::images).max_parallel_uploads(2),
            //#endregion forms/file-upload/parallel
        ])
    }
}

pub mod grid {
    use crate::models::Product;
    use halogen::form::{FileUpload, Form, PanelLayout};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/file-upload/grid
            FileUpload::new(Product::images)
                .image()
                .panel_layout(PanelLayout::Grid),
            //#endregion forms/file-upload/grid
        ])
    }
}

pub mod without_previews {
    use crate::models::Product;
    use halogen::form::{FileUpload, Form};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/file-upload/without-previews
            FileUpload::new(Product::images).image().without_previews(),
            //#endregion forms/file-upload/without-previews
        ])
    }
}

pub mod links {
    use crate::models::Product;
    use halogen::form::{FileUpload, Form};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/file-upload/links
            FileUpload::new(Product::manual).openable().downloadable(),
            //#endregion forms/file-upload/links
        ])
    }
}

pub mod without_deleting {
    use crate::models::Product;
    use halogen::form::{FileUpload, Form};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/file-upload/without-deleting
            FileUpload::new(Product::manual).without_deleting(),
            //#endregion forms/file-upload/without-deleting
        ])
    }
}

pub mod without_pasting {
    use crate::models::Product;
    use halogen::form::{FileUpload, Form};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/file-upload/without-pasting
            FileUpload::new(Product::manual).without_pasting(),
            //#endregion forms/file-upload/without-pasting
        ])
    }
}

pub mod file_names {
    use crate::models::Product;
    use halogen::form::{FileUpload, Form, Hidden};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/file-upload/file-names
            FileUpload::new(Product::manual).store_file_names_in(Product::manual_name),
            Hidden::new(Product::manual_name),
            //#endregion forms/file-upload/file-names
        ))
    }
}

pub mod file_name {
    use crate::models::Product;
    use halogen::form::{FileUpload, Form};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/file-upload/6
            // "Aria Headphones Manual.PDF" becomes "aria-headphones-manual.pdf".
            FileUpload::new(Product::manual)
                .file_name_with(|name: &str| name.to_lowercase().replace(' ', "-")),
            //#endregion forms/file-upload/6
        ])
    }
}

pub mod files_of_a_deleted_record {
    use crate::models::Product;
    use halogen::form::{FileUpload, Form};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/file-upload/8
            // The confirmation emails of past orders link to the manual.
            FileUpload::new(Product::manual).without_deleting_files_with_record(),
            //#endregion forms/file-upload/8
        ])
    }
}
