//! What the `visible_for` of a field in a filter's form hides: the field in the list's schema, and its value in the list
//! and its indicators, which The Forge's own filter has none of. The API refuses it.

use app::models::{Post, PostPolicy, Role, User};
use halogen::api::ApiAccess;
use halogen::form::{Form, TextInput};
use halogen::table::{Indicator, QueryFilter, Table, TextColumn};
use halogen::testing::prelude::*;
use laravel::db::Builder;
use laravel::foundation::Providers;
use laravel::http::Method;
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::support::{draft, forge, staff};

#[derive(halogen::Input, Serialize, Deserialize)]
struct Paid {
    least: Option<i64>,
    title: Option<String>,
}

#[halogen::resource(model = Post, policy = PostPolicy, without_tenant_scope, user = User, slug = "payments")]
impl halogen::ResourceHooks for PaymentResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((TextColumn::new(Post::title),))
            .filters((QueryFilter::new("paid")
                .schema(|form: Form<Paid>| {
                    form.components((
                        TextInput::new(Paid::least).visible_for(PostPolicy::view_fee),
                        TextInput::new(Paid::title),
                    ))
                })
                .query_with(|query: Builder<Post>, _user: &User, paid: &Paid| {
                    query
                        .when_some(paid.least, |query, least| query.filter(Post::fee.ge(least)))
                        .when_some(paid.title.clone(), |query, title| query.filter(Post::title.eq(title)))
                })
                .indicators_with(|paid: &Paid| {
                    let least = paid.least.map(|least| Indicator::new(format!("Paid {least}")));
                    least.into_iter().collect()
                }),))
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
    }
}

fn with_payments() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().resource::<PaymentResource>());
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = with_payments)]
async fn a_filter_leaves_out_the_fields_that_its_user_may_not_see(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let editor = staff(Role::Editor).await?;
    let first = draft(&editor, "Field notes from Da Nang").await?;
    let second = draft(&editor, "Field notes from Hoi An").await?;
    let most = ("filter[paid][least]", "999999999");
    let by_title = ("filter[paid][title]", "Field notes from Hoi An");

    for (reader, query, sees, shown) in [
        (&admin, vec![], true, vec![first.id, second.id]),
        (&admin, vec![most], true, vec![]),
        (&editor, vec![most], false, vec![first.id, second.id]),
        (&editor, vec![most, by_title], false, vec![second.id]),
    ] {
        let hidden = [first.id, second.id].into_iter().filter(|id| !shown.contains(id));
        let page = app
            .halogen()
            .tenant(&forge)
            .query(query.clone())
            .index::<PaymentResource>()
            .acting_as_past_challenge(reader)
            .await
            .assert_halogen();
        let props = serde_json::to_value(&page.page().props)?;
        let filters = props["resource"]["table"]["filters"].to_string();
        assert_eq!(filters.contains("least"), sees, "{:?}: {filters}", reader.role);
        assert!(filters.contains("title"), "{:?}: {filters}", reader.role);
        let indicators = props["filterIndicators"].to_string();
        let is_filtered = sees && query.contains(&most);
        assert_eq!(
            indicators.contains("Paid"),
            is_filtered,
            "{:?}: {indicators}",
            reader.role
        );
        page.assert_can_see_table_records(shown.clone())
            .assert_can_not_see_table_records(hidden);
    }

    let api = app.halogen().tenant(&forge).api(&editor);
    let by_title = "filter%5Bpaid%5D%5Btitle%5D=Field%20notes%20from%20Hoi%20An";
    api.request(Method::GET, &format!("/payments?{by_title}"))
        .await
        .assert_ok();
    // A script hears the same of the fee as of a field that the filter doesn't have.
    for field in ["least", "nothing"] {
        let sent = format!("/payments?filter%5Bpaid%5D%5B{field}%5D=999999999");
        for path in [sent.clone(), format!("{sent}&{by_title}")] {
            let refused = api.request(Method::GET, &path).await;
            refused.assert_unprocessable();
            assert_eq!(
                refused.json()["errors"],
                json!([{ "detail": "`filter[paid]`: The filter `paid` doesn't take this value." }]),
                "{path}"
            );
        }
    }
    Ok(())
}
