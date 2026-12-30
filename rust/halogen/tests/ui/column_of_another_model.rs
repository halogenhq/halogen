mod support;

use halogen::form::{Form, Select};
use halogen::global_search::GlobalSearchColumn;
use halogen::table::SortDirection;
use halogen::testing::{AssertableHalogenPage, FormData, TestPanel};
use halogen::{HasRelation, ModelResource, RecordAbility, ResourcePage};
use laravel::auth::Access;

support::model!(Post { id: i64, user_id: i64, title: String });
support::model!(User { id: i64, name: String });

/// What a relation method returns, as laravel-rust's `Builder<N>` does.
pub struct Query<N>(std::marker::PhantomData<N>);

impl Post {
    pub fn user(&self) -> Query<User> {
        Query(std::marker::PhantomData)
    }
}

impl<R: Fn(&Post) -> Query<N>, N: 'static> HasRelation<R> for Post {
    type Related = N;
}

struct PostResource;

impl ModelResource for PostResource {
    type Model = Post;
    type User = User;

    async fn check(_: &User, _: &Post, _: RecordAbility) -> laravel::Result<Access> {
        unimplemented!()
    }

    async fn check_create(_: &User) -> laravel::Result<Access> {
        unimplemented!()
    }

    fn page_url(_: ResourcePage<'_, Post>) -> laravel::Result<String> {
        unimplemented!()
    }

    async fn delete(_: &User, _: &Post) -> laravel::Result<()> {
        unimplemented!()
    }
}

fn test_kit(page: &AssertableHalogenPage<PostResource>, panel: TestPanel<'_, User>) {
    page.assert_table_column_exists(User::name);
    page.assert_has_form_errors([User::name]);
    let _ = panel.sort(Post::title, SortDirection::Desc).filter(User::name, "Ann");
    let _ = FormData::<Post>::new().set(User::name, "Ann");
}

fn main() {
    let _ = Form::<Post>::new()
        .components((Select::relationship(Post::user_id, User::name).searchable_columns([Post::title]),));
    let _ = GlobalSearchColumn::new::<Post, _>(User::name);
    // The column of a related record is the related model's.
    let _ = GlobalSearchColumn::relationship::<Post, _, _, _>(Post::user, "user", Post::title);
}
