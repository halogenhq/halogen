use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, ReplicateAction};
use halogen::ai::AiAccess;
use halogen::custom::CustomField;
use halogen::entries::{
    CodeEntry, ColorEntry, IconEntry, ImageEntry, Infolist, KeyValueEntry, TextEntry,
};
use halogen::form::{
    CodeEditor, ContainerSize, DateRangePicker, Derive, FileUpload, Flex, Form, Group,
    Hidden, KeyValue, Language, Money, RichEditor, RichEditorTool, Section, Select,
    TextInput, Toggle, ToggleButtons, field,
};
use halogen::table::{
    ColorColumn, FontFamily, FontWeight, ImageColumn, QueryFilter, SelectColumn,
    SelectFilter, Table, TextColumn, TextInputColumn, TextSize, ToggleColumn,
    UntranslatedFilter,
};
use halogen::{Color, Icon};
use laravel::db::Builder;
use laravel::model::joined;
use laravel::validation::Rule;

use crate::admin::Department;
use crate::admin::plugins::{ReorderPoint, ReorderPoints};
use crate::models::{Category, Product, ProductPolicy, ProductStatus, ProductTag, Tag};

/// What `Derive::Slug` writes: lowercase letters, marks and digits of any script, between
/// single dashes, as "Café Crème" gives `café-crème`.
const SLUG: &str =
    r"^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$";

/// The catalog: a list that searches the products by name, groups them by category and
/// filters them by status, category and low stock, with each one's photos, price, stock,
/// colors, status and place on the home page, which an admin changes in the row. A
/// product is written in a wide column, with its photos, its manual, its sale, its
/// specifications and what search engines read of it, beside an aside that keeps its
/// status and its category in view, and the whole team reads it on its View page.
#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    navigation_icon = Icon::Package,
    navigation_group = Department::Catalog,
    navigation_sort = 1,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        use RichEditorTool::*;

        form.components([Flex::new().from(ContainerSize::Xl3).schema((
            Group::new().schema((
                Section::new("Details").columns(2).schema((
                    TextInput::new(Product::name).required().max_length(255),
                    TextInput::new(Product::slug)
                        .derive_from(Product::name, Derive::Slug)
                        .required()
                        .max_length(255)
                        .regex(SLUG)
                        .unique(),
                    TextInput::new(Product::summary)
                        .translatable()
                        .max_length(160)
                        .column_span_full(),
                    RichEditor::new(Product::description)
                        .toolbar_buttons(&[
                            &[Bold, Italic, Link],
                            &[H2, H3, BulletList, OrderedList],
                            &[Undo, Redo],
                        ])
                        .column_span_full(),
                    KeyValue::new(Product::specifications)
                        .key_label("Specification")
                        .key_placeholder("Weight")
                        .value_placeholder("250 g")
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
                        .suffix("units"),
                    //#region extending/build-a-plugin/reorder-point-field
                    ReorderPoint::related("reorder_below", (), ReorderPoints)
                        .label("Reorder below")
                        .helper_text("Units. Empty for the shop's threshold.")
                        .rule(Rule::min_value(1))
                        .visible_for(ProductPolicy::create)
                        .disabled_when(field(Product::status).eq("archived")),
                    //#endregion extending/build-a-plugin/reorder-point-field
                )),
                Section::new("Media").schema((
                    FileUpload::new(Product::images)
                        .hidden_label()
                        .image()
                        .disk("public")
                        .directory("products")
                        .reorderable()
                        .max_files(8),
                    FileUpload::new(Product::manual)
                        .disk("public")
                        .directory("manuals")
                        .accepted_file_types(["application/pdf"])
                        .max_size(20_480)
                        .store_file_names_in(Product::manual_name)
                        .downloadable(),
                    Hidden::new(Product::manual_name),
                )),
                Section::new("Sale").columns(2).schema((
                    TextInput::new(Product::sale_price)
                        .prefix("$")
                        .min_value(0.0),
                    DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
                        .label("Runs")
                        .minutes_step(15),
                )),
                Section::new("Search engines")
                    .collapsible()
                    .schema([CodeEditor::new(Product::structured_data)
                        .label("Structured data")
                        .language(Language::Json)
                        .helper_text("JSON-LD that the product page adds to its own.")]),
            )),
            Group::new().without_grow().schema((
                Section::new("Status").schema((
                    ToggleButtons::new(Product::status)
                        .enum_options()
                        .enum_colors()
                        .enum_icons()
                        .default(ProductStatus::Draft)
                        .grouped()
                        .hidden_label(),
                    Toggle::new(Product::featured)
                        .helper_text("Shown on the store's home page."),
                )),
                Section::new("Organization").schema((
                    Select::tree(
                        Product::category_id,
                        Category::name,
                        Category::parent_id,
                    )
                    .label("Category")
                    .required(),
                    //#region forms/relationship-select/pivot-data
                    Select::belongs_to_many(Product::tags, Tag::name)
                        .preload()
                        .create_option_form()
                        .pivot_data(joined!(ProductTag { curated: true })),
                    //#endregion forms/relationship-select/pivot-data
                )),
            )),
        ))])
    }

    /// The product as the team reads it: what the store shows, what it costs the shop,
    /// which only the admins receive, and what search engines read of it, which loads
    /// once its section shows.
    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            TextEntry::new(Product::name)
                .hidden_label()
                .size(TextSize::Large)
                .weight(FontWeight::SemiBold)
                .column_span_full(),
            //#region forms/translatable-fields/entry
            TextEntry::new(Product::summary)
                .translatable()
                .placeholder("No summary")
                .column_span_full(),
            //#endregion forms/translatable-fields/entry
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
                .enum_labels()
                .enum_colors(),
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
            TextEntry::related::<ReorderPoints>("reorder_below")
                .label("Reorder below")
                .suffix(" units")
                .placeholder("The shop's threshold")
                .visible_for(ProductPolicy::create),
            ColorEntry::new(Product::colors)
                .placeholder("One color only")
                .wrap(),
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
                ImageColumn::new(Product::images)
                    .label("Photos")
                    .alt("Product photo")
                    .disk("public")
                    .square()
                    .stacked()
                    .limit(3),
                TextColumn::new(Product::name)
                    .description(Product::sku)
                    .sortable()
                    .searchable(),
                //#region forms/translatable-fields/column
                TextColumn::new(Product::summary)
                    .translatable()
                    .sortable()
                    .searchable()
                    .placeholder("No summary")
                    .toggleable(),
                //#endregion forms/translatable-fields/column
                TextColumn::new(Product::price).money("USD").sortable(),
                TextInputColumn::new(Product::stock)
                    .suffix("units")
                    .width("8rem")
                    .sortable(),
                TextColumn::related("reorder_below", ReorderPoints)
                    .label("Reorder below")
                    .placeholder("Default")
                    .visible_for(ProductPolicy::create),
                ColorColumn::new(Product::colors)
                    .label("Comes in")
                    .copyable()
                    .wrap(),
                SelectColumn::new(Product::status).enum_options().sortable(),
                ToggleColumn::new(Product::featured)
                    .on_icon(Icon::Star)
                    .on_color(Color::Warning),
            ))
            .groups([halogen::table::Group::relationship(
                Product::category,
                Category::name,
            )
            .collapsible()])
            .filters((
                SelectFilter::new(Product::status).enum_options(),
                SelectFilter::relationship(Product::category, Category::name)
                    .label("Category"),
                //#region forms/translatable-fields/filter
                UntranslatedFilter::new(Product::summary)
                    .label("Summary not translated into"),
                //#endregion forms/translatable-fields/filter
                // The products to reorder, below 10 units.
                QueryFilter::new("low_stock")
                    .label("Low stock")
                    .toggle()
                    .scope(|query: Builder<Product>| query.filter(Product::stock.lt(10))),
            ))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.group(
            ActionGroup::new()
                .add::<EditAction>()
                .add_with::<ReplicateAction>(|definition| {
                    definition
                        .label("Duplicate as a variant")
                        .mutate_record_data_with(|data, product: &Product| {
                            data.insert(
                                Product::slug,
                                format!("{}-variant", product.slug),
                            );
                            data.insert(Product::sku, format!("{}-V", product.sku));
                            data.insert(Product::status, ProductStatus::Draft);
                        })
                })
                .add::<DeleteAction>(),
        )
    }

    /// AI clients read the catalog and edit a product, such as its reorder point.
    fn ai() -> AiAccess<Self> {
        AiAccess::read().update()
    }
}
