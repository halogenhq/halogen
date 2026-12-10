mod support;

use halogen::form::Form;
use halogen::table::Table;
use support::{Post, PostPolicy, User};

// A tenant-owned resource names both its tenants and what holds a record's tenant, a path of its
// own model's, and a shared resource names no tenant.
#[halogen::resource(model = Post, policy = PostPolicy, user = User, tenant = User)]
impl WithoutOwnership {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

#[halogen::resource(model = Post, policy = PostPolicy, user = User, tenant_ownership_relationship = Post::user_id)]
impl WithoutTenant {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

#[halogen::resource(model = Post, policy = PostPolicy, user = User, tenant = User, tenant_ownership_relationship = User::id)]
impl OwnedByAnotherModel {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

#[halogen::resource(
    model = Post,
    policy = PostPolicy,
    user = User,
    tenant = User,
    tenant_ownership_relationship = Post::user_id,
    without_tenant_scope
)]
impl OwnedAndShared {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

fn main() {}
