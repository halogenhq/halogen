use halogen::entries::{CodeEntry, ColorEntry, IconEntry, ImageEntry, Infolist, KeyValueEntry, TextEntry};
use halogen::form::{
    ContainerSize, Derive, FileUpload, Flex, Form, Group, Language, Money, RichEditor, RichEditorTool, Section, Select,
    TextInput, Toggle, ToggleButtons,
};
use halogen::table::{FontFamily, FontWeight, SelectFilter, Table, TextColumn, TextSize};
use halogen::{HasColor, HasIcon, HasOptions, Icon};

use crate::admin::Department;
use crate::models::{Category, Product, ProductPolicy, ProductStatus, Tag};

/// What `Derive::Slug` writes: lowercase letters, marks and digits of any script, between single
/// dashes, as "Café Crème" gives `café-crème`.
const SLUG: &str = r"^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$";

/// The catalog. A product is written in a wide column beside an aside that keeps its status and its
/// category in view, and the whole team reads it on its View page.
#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    view = true,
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
                        .regex(SLUG)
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

    /// The product as the team reads it: what the store shows, what it costs the shop, which only the
    /// admins receive, and what search engines read of it, which loads once its section shows.
    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            TextEntry::new(Product::name)
                .hidden_label()
                .size(TextSize::Large)
                .weight(FontWeight::SemiBold)
                .column_span_full(),
            ImageEntry::new(Product::images)
                .alt("Photo of the product")
                .disk("public")
                .stacked()
                .limit(4)
                .size(96)
                .placeholder("No photos")
                .column_span_full(),
            TextEntry::new(Product::status)
                .badge()
                .labels(ProductStatus::options())
                .colors(ProductStatus::colors()),
            IconEntry::new(Product::featured)
                .boolean()
                .labels([(true, "On the home page"), (false, "Not featured")]),
            TextEntry::relationship(Product::category, Category::name).label("Category"),
            TextEntry::new(Product::sku)
                .label("SKU")
                .font_family(FontFamily::Mono)
                .copyable(),
            TextEntry::new(Product::price).money("USD"),
            TextEntry::new(Product::cost)
                .money("USD")
                .placeholder("Not set")
                .visible_for(ProductPolicy::view_cost),
            TextEntry::new(Product::stock).numeric(0).suffix(" units"),
            ColorEntry::new(Product::colors).placeholder("One color only").wrap(),
            TextEntry::new(Product::description)
                .html()
                .placeholder("Not written yet")
                .column_span_full(),
            KeyValueEntry::new(Product::specifications)
                .key_label("Specification")
                .placeholder("No specifications")
                .column_span_full(),
            Section::new("Search engines").lazy().collapsible().schema((
                TextEntry::new(Product::keywords)
                    .separator(",")
                    .badge()
                    .placeholder("No keywords")
                    .column_span_full(),
                CodeEntry::new(Product::structured_data)
                    .label("Structured data")
                    .language(Language::Json)
                    .copyable()
                    .placeholder("None")
                    .column_span_full(),
            )),
        ))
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
