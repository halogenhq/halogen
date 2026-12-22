# A resource under tenants and in several panels

What a resource declares about its tenant, what a feature must keep to it, and how one definition serves more than one panel. The panel's own side, the tenant's routes, its identification, its domains and its billing, is in the packages skill's [tenants.md](../../writing-halogen-rust-packages/references/tenants.md).

## Ownership

`TenantOwnership` in `rust/halogen/src/tenancy/ownership.rs` says whose a resource's records are:

| The resource declares | The records belong to |
|---|---|
| `tenant = Publication, tenant_ownership_relationship = Post::publication_id` | The tenant whose key the column holds |
| `.. = Comment::post` | The tenant of their `#[belongs_to]` parent, whose model has a tenant-owned resource in the panel |
| `.. = User::publications` | Each tenant that the `#[belongs_to_many]` join table links |
| `without_tenant_scope` | Every tenant |
| `store = ..` | Whatever the store keeps to, which reads `halogen::tenancy::key` itself |

- In a panel with tenants, a resource that declares neither its tenant nor `without_tenant_scope` fails the boot. So does a tenant's resource in a panel without tenants, or with tenants of another type.
- The ownership column is never an `Option`.
- A model has one owner in every panel, which `register_owner` keeps by type. A shared resource, a relation manager or an option form that writes the model finds it with `owner_of`.

## What the macro writes for it

`rust/halogen-macros/src/resource/tenancy.rs` emits:

- **The scope,** which every query starts from, before the resource's `query` hook. Without an identified tenant it reaches nothing.
- **The fill,** which writes the request's tenant into a create, whatever the input says.
- **The check after a save,** which rolls the write back with a `403` when the request's tenant doesn't own the record.
- **The scoped `unique` rule,** so that two tenants may each have a value.

The boot refuses what would go around it: a field or an editable column that writes the owner, a search, a filter or a query builder constraint over it, and `unique()` on a record owned through its parent without `unique_in`.

## What a feature keeps to the tenant

laravel-rust has no global scopes, so a query that you write yourself keeps to nothing. For each new read or write:

- Start from `R::scoped_query(&user)`, or from the related resource's own query. Never start from `Model::query()`.
- Resolve a related record, an option or a key that the browser sent through the related resource, so that another tenant's key is a validation error, not a write.
- Put the tenant in every cache key, as `tenancy::ownership::cache_scope` does for a widget's, and in every channel name.
- Carry the tenant with a job through `Workplace`.
- Build a URL with the panel's or the page's `url`, which follows the request's tenant.
- Add the resource to `assert_tenant_isolation` and `assert_tenant_owns` in the host's tests. A shared resource is a row of the coverage map instead.

## Several panels

A panel is a type: `Panel<U, P: PanelId>`, with `Admin` as the default. One resource, page, widget or action serves every panel that registers it. In order of preference, let it differ by:

1. **Its registration.** `.page_with::<P>(|page| ..)`, `.custom_page_with::<P>(..)`, `widgets.add_with::<W>(..)`, and `.configured_resource(..)` for a resource under another slug.
2. **Its actions' lists.** `actions.in_panel::<Write>(|actions| ..)` adds an action in one panel alone. Another panel neither shows it nor runs it.
3. **A question in its code.** `halogen::is_panel::<Write>()`, or a widget's `context.is_panel::<Write>()`.

Never compare a panel's ID or its path as a string.

- A link inside a panel uses `url`, and a link into another panel `url_in::<Write>(..)`.
- A handler is generic over the panel, so both panels route it under their own paths.
- `resources_with(|resource, additions| ..)` adds actions and columns to every resource of one panel, as a plugin does. The resource's policy still decides.
- The labels that a panel names differently come from a catalog that it adds with `.catalog::<C>()`.

The Forge has both panels: the staff's `/admin` (`rust/examples/demo/src/admin/`) and the contributors' `/write` (`rust/examples/demo/src/write/`).
