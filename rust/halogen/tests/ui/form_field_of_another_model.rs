mod support;

use halogen::testing::AssertableHalogenPage;
use halogen::{ModelResource, RecordAbility, ResourcePage};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

support::model!(Post { id: i64, title: String });
support::model!(User { id: i64, name: String });

/// The fields of a newsletter's form, which no post's form has.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct Newsletter {
    pub subject: String,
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

fn assert(page: &AssertableHalogenPage<PostResource>) {
    page.assert_form_field_exists(Newsletter::subject);
}

fn main() {}
