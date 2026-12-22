//! The samples of docs/users/policies.md.

pub mod required_abilities {
    //#region users-and-access/policies/1
    use laravel::auth::{Access, policy};

    use crate::models::{Order, User};

    pub struct OrderPolicy;

    #[policy]
    impl OrderPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn create(_user: &User) -> bool {
            true
        }

        pub fn update(_user: &User, _order: &Order) -> bool {
            true
        }

        pub fn delete(user: &User, _order: &Order) -> Access {
            if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin deletes an order.")
            }
        }
    }
    //#endregion users-and-access/policies/1
}

pub mod record_abilities {
    //#region users-and-access/policies/records
    use laravel::auth::policy;

    use crate::models::{Product, ProductStatus, User};

    pub struct ProductPolicy;

    #[policy]
    impl ProductPolicy {
        pub fn view(user: &User, product: &Product) -> bool {
            user.is_admin() || product.status != ProductStatus::Archived
        }

        pub fn view_activity(user: &User, _product: &Product) -> bool {
            user.is_admin()
        }

        pub fn restore(user: &User, _product: &Product) -> bool {
            user.is_admin()
        }

        pub fn force_delete(_user: &User, _product: &Product) -> bool {
            false
        }
    }
    //#endregion users-and-access/policies/records
}

pub mod list_abilities {
    //#region users-and-access/policies/lists
    use laravel::auth::policy;

    use crate::models::User;

    pub struct CategoryPolicy;

    #[policy]
    impl CategoryPolicy {
        pub fn reorder(user: &User) -> bool {
            user.is_admin()
        }

        pub fn export(user: &User) -> bool {
            user.is_admin()
        }

        pub fn import(user: &User) -> bool {
            user.is_admin()
        }

        pub fn share_views(user: &User) -> bool {
            user.is_admin()
        }
    }
    //#endregion users-and-access/policies/lists
}

pub mod discussion_abilities {
    //#region users-and-access/policies/discussions
    use laravel::auth::{Access, policy};

    use crate::models::{Order, User};

    pub struct OrderPolicy;

    #[policy]
    impl OrderPolicy {
        pub fn discuss(_user: &User, order: &Order) -> Access {
            if order.status.is_open() {
                Access::allow()
            } else {
                Access::deny("This order's discussion is closed.")
            }
        }

        pub fn moderate_discussion(user: &User, _order: &Order) -> bool {
            user.is_admin()
        }
    }
    //#endregion users-and-access/policies/discussions
}

pub mod user_abilities {
    //#region users-and-access/policies/revoke-ai-access
    use laravel::auth::policy;

    use crate::models::User;

    pub struct TeamPolicy;

    #[policy]
    impl TeamPolicy {
        pub fn revoke_ai_access(user: &User, _member: &User) -> bool {
            user.is_admin()
        }
    }
    //#endregion users-and-access/policies/revoke-ai-access
}

pub mod reuse_in_action {
    //#region users-and-access/policies/reuse
    use halogen::action::Action;
    use halogen::{ActionDefinition, ActionResult, ModelResource, RecordAbility};
    use laravel::auth::Access;

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, User};

    #[derive(halogen::Action)]
    pub struct ClearNotes;

    impl Action<OrderResource> for ClearNotes {
        type Input = ();

        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition
        }

        async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
            OrderResource::check(user, order, RecordAbility::Update).await
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            order.update().notes(None::<String>).await?;
            Ok(ActionResult::success("The notes are gone."))
        }
    }
    //#endregion users-and-access/policies/reuse
}
