mod support;

use halogen::macro_support::RecordPage;
use halogen::testing::AssertableHalogenPage;
use halogen::{ModelResource, RecordAbility};
use laravel::auth::Access;

support::model!(Post { id: i64, title: String });
support::model!(User { id: i64, name: String });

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

    fn index_url() -> laravel::Result<String> {
        unimplemented!()
    }

    fn record_url(_: &Post, _: RecordPage) -> laravel::Result<String> {
        unimplemented!()
    }

    async fn delete(_: &User, _: &Post) -> laravel::Result<()> {
        unimplemented!()
    }
}

fn assert(page: &AssertableHalogenPage<PostResource>) {
    page.assert_table_column_exists(User::name);
    page.assert_has_form_errors([User::name]);
}

fn main() {}
