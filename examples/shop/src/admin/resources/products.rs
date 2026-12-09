use halogen::form::{
    ContainerSize, Derive, FileUpload, Flex, Form, Group, Money, RichEditor, RichEditorTool, Section, Select,
    TextInput, Toggle, ToggleButtons,
};
use halogen::table::{SelectFilter, Table, TextColumn};
use halogen::{HasColor, HasIcon, HasOptions, Icon};

use crate::admin::Department;
use crate::models::{Category, Product, ProductPolicy, ProductStatus, Tag};

/// The catalog. A product is written in a wide column beside an aside that keeps its status and its
/// category in view.
#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    navigation_icon = Icon::Package,
    navigation_group = Department::Catalog,
    navigation_sort = 1,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        use RichEditorTool::*;

        form.components((Flex::new().from(ContainerSize::Xl3).schema((
            Group::new().schema((
                Section::new("Details").columns(2).schema((
                    TextInput::new(Product::name).required().max_length(255),
                    TextInput::new(Product::slug)
                        .derive_from(Product::name, Derive::Slug)
                        .required()
                        .max_length(255)
                        .regex("^[a-z0-9]+(?:-[a-z0-9]+)*$")
                        .unique(),
                    RichEditor::new(Product::description)
                        .toolbar_buttons(&[&[Bold, Italic, Link], &[H2, H3, BulletList, OrderedList], &[Undo, Redo]])
                        .column_span_full(),
                )),
                Section::new("Pricing & inventory").columns(3).schema((
                    TextInput::new(Product::price)
                        .prefix("$")
                        .required()
                        .min_value(0.0)
                        .mask(Money {
                            thousands: ',',
                            decimal: '.',
                            precision: 2,
                        }),
                    TextInput::new(Product::sku)
                        .label("SKU")
                        .required()
                        .max_length(32)
                        .unique(),
                    TextInput::new(Product::stock)
                        .min_value(0)
                        .default(0)
                        .suffix("units")
                        .helper_text("Reordered below 10 units."),
                )),
                Section::new("Media").schema((FileUpload::new(Product::images)
                    .hidden_label()
                    .image()
                    .disk("public")
                    .directory("products")
                    .reorderable()
                    .max_files(8),)),
            )),
            Group::new().without_grow().schema((
                Section::new("Status").schema((
                    ToggleButtons::new(Product::status)
                        .options(ProductStatus::options())
                        .colors(ProductStatus::colors())
                        .icons(ProductStatus::icons())
                        .default(ProductStatus::Draft)
                        .grouped()
                        .hidden_label(),
                    Toggle::new(Product::featured).helper_text("Shown on the store's home page."),
                )),
                Section::new("Organization").schema((
                    Select::tree(Product::category_id, Category::name, Category::parent_id)
                        .label("Category")
                        .required(),
                    Select::belongs_to_many(Product::tags, Tag::name)
                        .preload()
                        .create_option_form(),
                )),
            )),
        )),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns((
                TextColumn::new(Product::name)
                    .description(Product::sku)
                    .sortable()
                    .searchable(),
                TextColumn::relationship(Product::category, Category::name).label("Category"),
                TextColumn::new(Product::price).money("USD").sortable(),
                TextColumn::new(Product::stock).numeric(0).sortable(),
                TextColumn::new(Product::status)
                    .badge()
                    .labels(ProductStatus::options())
                    .colors(ProductStatus::colors())
                    .sortable(),
            ))
            .filters((
                SelectFilter::new(Product::status).options(ProductStatus::options()),
                SelectFilter::relationship(Product::category, Category::name).label("Category"),
            ))
    }
}
