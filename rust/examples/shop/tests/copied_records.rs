//! What a copy brings beside the record's own values: the items of the repeaters that
//! `copied_items` names, which `mutate_record_data_with` changes, and the records that a
//! field chooses among many, unless `excluded_attributes` names it.

use app::models::{
    Category, Product, ProductPolicy, Tag, TagPolicy, User, keeps_catalog,
};
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen::action::{Actions, Attribute, ReplicateAction};
use halogen::ai::AiAccess;
use halogen::form::{Form, Repeater, Select, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::assert_panel_boots;
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::auth::{Access, policy};
use laravel::model::create;
use laravel::testing::prelude::*;

/// The team opens shelves, and the admins alone fill them.
pub struct ShelfPolicy;

#[policy]
impl ShelfPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _category: &Category) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(user: &User, _category: &Category) -> Access {
        keeps_catalog(user)
    }

    pub fn delete(user: &User, _category: &Category) -> Access {
        keeps_catalog(user)
    }
}

#[halogen::resource(model = Category, policy = ShelfPolicy, user = User, record_title_attribute = Category::name)]
impl halogen::ResourceHooks for CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required(),
            TextInput::new(Category::slug).required(),
            Repeater::has_many(Category::products).schema(|product: Form<Product>| {
                product.components((
                    TextInput::new(Product::name).required(),
                    TextInput::new(Product::slug).required(),
                    TextInput::new(Product::sku).required(),
                    TextInput::new(Product::price).required(),
                ))
            }),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_with::<ReplicateAction>(|definition| {
            definition
                .copied_items(Category::products)
                .mutate_record_data_with(|data, category: &Category| {
                    data.insert(Category::slug, format!("{}-copy", category.slug));
                    let mut products = data.items(Category::products);
                    products.retain(|product| {
                        product.get(Product::name).as_deref() != Some("Left behind")
                    });
                    for product in &mut products {
                        let sku = product.get(Product::sku).unwrap_or_default();
                        product.insert(Product::slug, format!("{sku}-copy"));
                        product.insert(Product::sku, format!("{sku}-C"));
                    }
                    data.insert_items(Category::products, products);
                })
        })
    }
}

#[halogen::resource(model = Tag, policy = TagPolicy, user = User)]
impl halogen::ResourceHooks for TagResource {
    fn form(form: Form<Tag>) -> Form<Tag> {
        form.components((TextInput::new(Tag::name).required(),))
    }

    fn table(table: Table<Tag>) -> Table<Tag> {
        table.columns((TextColumn::new(Tag::name),))
    }
}

#[halogen::resource(model = Product, policy = ProductPolicy, user = User, record_title_attribute = Product::name)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required(),
            TextInput::new(Product::slug).required(),
            TextInput::new(Product::sku).required(),
            TextInput::new(Product::price).required(),
            Select::relationship(Product::category_id, Category::name).required(),
            Select::belongs_to_many(Product::tags, Tag::name),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_with::<ReplicateAction>(|definition| {
            definition
                .excluded_attributes([Attribute::relationship(Product::tags)])
                .mutate_record_data_with(|data, product: &Product| {
                    data.insert(Product::slug, format!("{}-copy", product.slug));
                    data.insert(Product::sku, format!("{}-C", product.sku));
                })
        })
    }
}

/// The products again, whose copy takes the items of a relation that no repeater holds.
#[halogen::resource(model = Product, policy = ProductPolicy, user = User, slug = "bare-products")]
impl halogen::ResourceHooks for BareProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required(),
            TextInput::new(Product::slug).required(),
            TextInput::new(Product::sku).required(),
            TextInput::new(Product::price).required(),
            Select::relationship(Product::category_id, Category::name).required(),
            Select::belongs_to_many(Product::tags, Tag::name),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_with::<ReplicateAction>(|definition| {
            definition.copied_items((Product::order_items, Product::tags))
        })
    }
}

/// The tags again, whose copy its access opens to AI.
#[halogen::resource(model = Tag, policy = TagPolicy, user = User, slug = "open-tags")]
impl halogen::ResourceHooks for OpenTagResource {
    fn form(form: Form<Tag>) -> Form<Tag> {
        form.components((TextInput::new(Tag::name).required(),))
    }

    fn table(table: Table<Tag>) -> Table<Tag> {
        table.columns((TextColumn::new(Tag::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ReplicateAction>()
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read().action::<ReplicateAction>()
    }
}

fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<CategoryResource>()
        .resource::<ProductResource>()
        .resource::<TagResource>()
}

fn catalog() -> Application {
    app::testing::create_with(panel())
}

#[laravel::test(app = catalog)]
async fn a_copy_takes_the_items_of_the_repeaters_that_it_names(
    app: Application,
) -> laravel::Result<()> {
    let category = create!(Category::factory() { name: "Hi-fi", slug: "hi-fi" }).await?;
    for (name, sku) in [
        ("Aria", "aud-1"),
        ("Left behind", "aud-2"),
        ("Echo", "aud-3"),
    ] {
        create!(Product::factory() {
            category: &category,
            name: name,
            sku: sku,
        })
        .await?;
    }
    let admin = User::factory().create().await?;

    app.halogen()
        .call_action::<CategoryResource, ReplicateAction>(category.id, ())
        .acting_as(&admin)
        .await
        .assert_redirect();
    let copy = Category::first_where(Category::slug.eq("hi-fi-copy"))
        .await?
        .expect("the copy");
    let products = copy.products().order_by(Product::id).get().await?;
    let copied: Vec<_> = products
        .iter()
        .map(|product| (product.name.as_str(), product.sku.as_str()))
        .collect();
    assert_eq!(copied, [("Aria", "aud-1-C"), ("Echo", "aud-3-C")]);
    assert_eq!(category.products().count().await?, 3);
    Ok(())
}

#[laravel::test(app = catalog)]
async fn a_copy_goes_without_the_items_that_its_user_may_not_create(
    app: Application,
) -> laravel::Result<()> {
    let category = create!(Category::factory() { name: "Hi-fi", slug: "hi-fi" }).await?;
    create!(Product::factory() { category: &category }).await?;
    let staff = User::factory().staff().create().await?;

    app.halogen()
        .call_action::<CategoryResource, ReplicateAction>(category.id, ())
        .acting_as(&staff)
        .from("/admin/categories")
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("toasts.0.body", "Hi-fi (not copied: Products)");
    let copy = Category::first_where(Category::slug.eq("hi-fi-copy"))
        .await?
        .expect("the copy");
    assert_eq!(copy.products().count().await?, 0);
    Ok(())
}

#[laravel::test(app = catalog)]
async fn a_copy_leaves_out_the_choices_that_it_excludes(
    app: Application,
) -> laravel::Result<()> {
    let product = create!(Product::factory() { slug: "aria" }).await?;
    let tag = Tag::factory().create().await?;
    product.tags().attach([tag.id]).await?;
    let admin = User::factory().create().await?;

    app.halogen()
        .call_action::<ProductResource, ReplicateAction>(&product.slug, ())
        .acting_as(&admin)
        .await
        .assert_redirect();
    let copy = Product::first_where(Product::slug.eq("aria-copy"))
        .await?
        .expect("the copy");
    assert_eq!(copy.tags().count().await?, 0);
    assert_eq!(product.tags().count().await?, 1);
    Ok(())
}

#[test]
#[should_panic(
    expected = "the resource `bare-products`'s `replicate` action copies the items of `order_items`, which the \
                create form has no repeater of: add one, or leave it out of `copied_items`"
)]
fn a_copy_takes_items_that_a_repeater_of_the_form_holds() {
    assert_panel_boots(&panel().resource::<BareProductResource>());
}

#[test]
#[should_panic(
    expected = "the resource `open-tags`'s `ai` opens the action `replicate`, which only the panel's pages run: open \
                creating a record, which takes the values of the copy"
)]
fn a_copy_opens_to_no_program() {
    assert_panel_boots(&panel().resource::<OpenTagResource>());
}
