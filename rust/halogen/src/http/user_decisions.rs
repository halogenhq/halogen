// The sidebar, the page and its actions ask the same of a policy about the user alone.

use std::any::TypeId;
use std::hash::Hash;

use laravel::auth::{Access, Authenticatable};
use laravel::context::Context;
use laravel::http::Method;

use super::memo;
use crate::tenancy::Identified;

#[derive(Hash)]
struct OnlyReads;

pub(crate) async fn enter(method: &Method) {
    if matches!(*method, Method::GET | Method::HEAD) {
        memo::mark(OnlyReads).await;
    }
}

// Everything that the answer depends on beside the database, so that another user, as an impersonated one, and another
// tenant of the same request are asked about on their own.
#[derive(Hash)]
struct Asked<K> {
    of: K,
    panel: Option<String>,
    tenant: Option<(String, String, String)>,
    user: Option<String>,
}

// What the resource or the page `of` says of `ability` for `user`, or a guest, once while a request only reads. A write
// asks each time, as what it wrote may change the answer, such as that of a policy that limits a user's records.
pub(crate) async fn decided_once<U: Authenticatable>(
    of: TypeId,
    ability: &'static str,
    user: Option<&U>,
    ask: impl Future<Output = laravel::Result<Access>> + Send,
) -> laravel::Result<Access> {
    let user = user.map(|user| serde_json::to_string(&user.auth_id())).transpose()?;
    decided_by((of, ability), user, ask).await
}

// What `ask` says of the user whom `user` names, or a guest, about `of`, once while a request only reads, such as about
// a policy's method, which a resource and a field's `visible_for` both ask.
pub(crate) async fn decided_by<K: Hash + Send + 'static>(
    of: K,
    user: Option<String>,
    ask: impl Future<Output = laravel::Result<Access>> + Send,
) -> laravel::Result<Access> {
    if Context::current().is_none() || !memo::is_marked(OnlyReads).await {
        return ask.await;
    }
    let asked = Asked {
        of,
        panel: crate::panel::current_name(),
        tenant: Identified::current().map(|tenant| {
            let key = tenant.key.to_string();
            (tenant.current.model, tenant.current.segment, key)
        }),
        user,
    };
    memo::once_borrowed(asked, ask).await
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use serde_json::json;

    use super::*;
    use crate::tenancy::Current;
    use crate::testing::FixtureUser;

    struct Posts;
    struct Comments;

    #[derive(Default)]
    struct Policy(AtomicUsize);

    impl Policy {
        async fn lets<R: 'static>(&self, user: Option<&FixtureUser>, ability: &'static str, allows: bool) -> bool {
            let ask = async {
                self.0.fetch_add(1, Ordering::Relaxed);
                Ok(Access::from(allows))
            };
            let decided = decided_once(TypeId::of::<R>(), ability, user, ask).await;
            decided.unwrap().allowed()
        }

        fn asked(&self) -> usize {
            self.0.swap(0, Ordering::Relaxed)
        }
    }

    fn application() -> laravel::Application {
        laravel::Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    fn title(key: i64, segment: &str) -> Identified {
        Identified {
            key: json!(key),
            current: Current {
                model: "Publication".into(),
                segment: segment.into(),
                route_key: Some(segment.into()),
                name: segment.into(),
                avatar_url: None,
                label: None,
            },
        }
    }

    #[laravel::test(app = application)]
    async fn an_impersonated_user_and_a_guest_get_answers_of_their_own(_app: laravel::Application) {
        let (policy, admin, author) = (
            Policy::default(),
            FixtureUser::new(1, "Ann"),
            FixtureUser::new(2, "Bao"),
        );
        enter(&Method::GET).await;
        for _ in 0..2 {
            assert!(policy.lets::<Posts>(Some(&admin), "create", true).await);
            assert!(!policy.lets::<Posts>(Some(&author), "create", false).await);
            assert!(!policy.lets::<Posts>(None, "create", false).await);
        }
        assert_eq!(policy.asked(), 3);
    }

    #[laravel::test(app = application)]
    async fn a_user_who_switches_tenants_gets_an_answer_in_each(_app: laravel::Application) {
        let (policy, editor) = (Policy::default(), FixtureUser::new(1, "Ann"));
        let (forge, anvil) = (title(1, "forge"), title(2, "anvil"));
        enter(&Method::GET).await;
        for _ in 0..2 {
            forge.enter();
            assert!(policy.lets::<Posts>(Some(&editor), "create", true).await);
            anvil.enter();
            assert!(!policy.lets::<Posts>(Some(&editor), "create", false).await);
            Identified::leave();
            assert!(!policy.lets::<Posts>(Some(&editor), "create", false).await);
        }
        assert_eq!(policy.asked(), 3);
    }

    #[laravel::test(app = application)]
    async fn each_panel_resource_and_ability_has_an_answer_of_its_own(_app: laravel::Application) {
        let (policy, editor) = (Policy::default(), FixtureUser::new(1, "Ann"));
        enter(&Method::HEAD).await;
        for _ in 0..2 {
            laravel::context::add_hidden(crate::panel::CURRENT, "admin");
            assert!(policy.lets::<Posts>(Some(&editor), "view_any", true).await);
            assert!(!policy.lets::<Posts>(Some(&editor), "create", false).await);
            assert!(!policy.lets::<Comments>(Some(&editor), "view_any", false).await);
            laravel::context::add_hidden(crate::panel::CURRENT, "write");
            assert!(!policy.lets::<Posts>(Some(&editor), "view_any", false).await);
        }
        assert_eq!(policy.asked(), 4);
    }

    #[laravel::test(app = application)]
    async fn a_write_asks_each_time(_app: laravel::Application) {
        let (policy, author) = (Policy::default(), FixtureUser::new(2, "Bao"));
        enter(&Method::POST).await;
        assert!(policy.lets::<Posts>(Some(&author), "create", true).await);
        assert!(!policy.lets::<Posts>(Some(&author), "create", false).await);
        assert_eq!(policy.asked(), 2);
    }
}
