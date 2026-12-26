//! The related records that a form edits where their own resource has a trash: a category's
//! products in a repeater, and the one record of a layout.

use app::models::{
    Category, CategoryPolicy, Customer, CustomerPolicy, Order, OrderPolicy, Product,
    ProductPolicy, User,
};
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen::form::{DateTimePicker, Fieldset, Form, Group, Repeater, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::FieldPath;
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::auth::policy;
use laravel::model::{HasOne, create, model};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    user = User,
    record_title_attribute = Product::name,
    soft_deletes = Product::deleted_at
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required(),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name),))
    }
}

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    user = User,
    record_title_attribute = Customer::name,
    soft_deletes = Customer::deleted_at
)]
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::name).required(),))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name),))
    }
}

#[halogen::resource(model = Category, policy = CategoryPolicy, user = User, record_title_attribute = Category::name)]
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
}

#[halogen::resource(model = Order, policy = OrderPolicy, user = User, record_title_attribute = Order::number)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).required(),
            TextInput::new(Order::total).required(),
            TextInput::new(Order::shipping_country).required(),
            DateTimePicker::new(Order::placed_at).required(),
            Group::belongs_to(Order::customer).schema(|customer: Form<Customer>| {
                customer.components((
                    TextInput::new(Customer::name).required(),
                    TextInput::new(Customer::email).required(),
                    TextInput::new(Customer::country).required(),
                ))
            }),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number),))
    }
}

/// A category with the one product that a `#[has_one]` relates.
#[model(table = "categories")]
pub struct Shelf {
    pub id: i64,
    pub name: String,

    #[has_one(foreign_key = "category_id")]
    pub pick: HasOne<Option<Product>>,
}

struct ShelfPolicy;

#[policy]
impl ShelfPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _shelf: &Shelf) -> bool {
        true
    }

    pub fn delete(_user: &User, _shelf: &Shelf) -> bool {
        false
    }
}

#[halogen::resource(model = Shelf, policy = ShelfPolicy, user = User)]
impl halogen::ResourceHooks for ShelfResource {
    fn form(form: Form<Shelf>) -> Form<Shelf> {
        form.components((
            TextInput::new(Shelf::name).required(),
            Fieldset::has_one(Shelf::pick).schema(|pick: Form<Product>| {
                pick.components((
                    TextInput::new(Product::name).required(),
                    TextInput::new(Product::slug).required(),
                    TextInput::new(Product::sku).required(),
                    TextInput::new(Product::price).required(),
                ))
            }),
        ))
    }

    fn table(table: Table<Shelf>) -> Table<Shelf> {
        table.columns((TextColumn::new(Shelf::name),))
    }
}

fn catalog() -> Application {
    app::testing::create_with(
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<ProductResource>()
            .resource::<CustomerResource>()
            .resource::<CategoryResource>()
            .resource::<OrderResource>()
            .resource::<ShelfResource>(),
    )
}

fn sent(product: &Product, name: &str) -> serde_json::Value {
    json!({
        "id": product.id,
        "name": name,
        "slug": product.slug,
        "sku": product.sku,
        "price": product.price,
    })
}

#[laravel::test(app = catalog)]
async fn a_repeater_leaves_out_the_trash_and_puts_what_it_drops_there(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let category = Category::factory().create().await?;
    let kept = create!(Product::factory() { category: &category }).await?;
    let dropped = create!(Product::factory() { category: &category }).await?;
    let gone = create!(Product::factory() {
        category: &category,
        deleted_at: Some(Timestamp::UNIX_EPOCH),
    })
    .await?;

    app.halogen()
        .edit::<CategoryResource>(category.id)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("record.products.0.id", kept.id)
        .equals("record.products.1.id", dropped.id)
        .missing("record.products.2");
    let input = json!({
        "name": category.name,
        "slug": category.slug,
        "products": [sent(&kept, "Kept")],
    });
    app.halogen()
        .update_raw::<CategoryResource>(category.id, input)
        .acting_as(&admin)
        .await
        .assert_redirect();

    let kept = Product::find_or_fail(kept.id).await?;
    assert_eq!((kept.name.as_str(), kept.deleted_at), ("Kept", None));
    let dropped = Product::find(dropped.id)
        .await?
        .expect("it is in the trash");
    assert!(dropped.deleted_at.is_some());
    let gone = Product::find_or_fail(gone.id).await?;
    assert_eq!(gone.deleted_at, Some(Timestamp::UNIX_EPOCH));
    Ok(())
}

#[laravel::test(app = catalog)]
async fn a_layout_whose_record_is_in_the_trash_is_left_out(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let order = Order::factory().create().await?;
    let mut customer = Customer::find_or_fail(order.customer_id).await?;
    let category = Category::factory().create().await?;
    let mut pick = create!(Product::factory() { category: &category }).await?;
    customer.update().deleted_at(laravel::now()).await?;
    pick.update().deleted_at(laravel::now()).await?;

    app.halogen()
        .edit::<OrderResource>(&order.number)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .missing("record.customer")
        .resource::<OrderResource>()
        .assert_form_field_exists(Order::number)
        .assert_form_field_does_not_exist(FieldPath::relationship(Order::customer));
    app.halogen()
        .edit::<ShelfResource>(category.id)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .missing("record.pick")
        .resource::<ShelfResource>()
        .assert_form_field_does_not_exist(FieldPath::relationship(Shelf::pick));

    let input = json!({
        "name": "Audio",
        "pick": { "name": "Another", "slug": "another", "sku": "SKU-1", "price": "5.00" },
    });
    app.halogen()
        .update_raw::<ShelfResource>(category.id, input)
        .acting_as(&admin)
        .await
        .assert_redirect();
    let category = Category::find_or_fail(category.id).await?;
    assert_eq!(category.name, "Audio");
    assert_eq!(category.products().count().await?, 1);
    assert_eq!(
        Order::find_or_fail(order.id).await?.customer_id,
        customer.id
    );
    Ok(())
}
