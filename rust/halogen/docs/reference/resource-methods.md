# Resource Methods

Look up every option of a resource and the page that explains it.

## Introduction

A resource gives your team pages to manage one kind of record. This one lists the orders of a store and lets people find, create and edit them:

```rs title="src/admin/resources/orders.rs" preview="An Orders list that spans the whole width of the page, with a search field and a sortable Number column."
use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Icon, Width};

use crate::admin::Department;
use crate::models::{Customer, Order, OrderPolicy};

/// The customers' orders, which the team ships from the list.
#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number,
    version = Order::lock_version,
    navigation_icon = Icon::ShoppingCart,
    navigation_group = Department::Sales,
    navigation_sort = 1,
    max_content_width = Width::Full,
    globally_searchable_attributes = [Order::number, (Order::customer, Customer::name)]
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number)
                .prefix("#")
                .required()
                .max_length(20)
                .unique(),
            Select::relationship(Order::customer_id, Customer::name)
                .searchable()
                .required(),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).sortable().searchable()])
    }
}
```

This page lists every option you may add. The first column of each table leads to the page that explains the option, with an example.

You set an option in one of two places. A name with parentheses, such as `form()`, is a method that you write in the `impl` block. Any other name, such as `slug`, is an argument of `#[halogen::resource]`. If an argument has no value, such as `simple`, write only its name.

A resource with a model implements `halogen::ResourceHooks`. One with a `store` implements `halogen::StoreHooks`. In return, it gets methods that you call yourself, such as `scoped_query` and `url`. The tables say so where you find them.

The block may only hold the methods with parentheses. Put your own functions in another `impl` block.

## Choosing the records

These options connect the resource to your data and say who may use it:

| Option | Method | Does |
|---|---|---|
| [Model](../resources/index.md#generating-a-resource) | `model` | Choose the model whose records it manages. |
| [Another source](../resources/custom-data-sources.md) | `store` | Read and save records that aren't in your database. |
| [Policy](../users/policies.md) | `policy` | Decide who may see and change the records. |
| [User](../users/authorization.md) | `user` | Name the user model. The default is `crate::models::User`. |
| [Scope](../users/authorization.md#scoping) | `query()` | Choose the records that each user reaches. |
| [Same scope elsewhere](../users/authorization.md#reuse-the-scope-in-your-own-code) | `scoped_query` | Call it to start a query of your own from those records. |
| [Trash](../resources/deleting-records.md) | `soft_deletes` | Keep deleted records so that they can be restored. |
| [All columns](../production/security.md#sending-whole-records) | `without_projection` | Send whole records to the browser. |

:::warning
By default, the browser receives only the values that a page shows, with the record's key in the address and its title. Without the projection, it receives every column of the record, including the ones you don't display.
:::

## Naming the resource

These options choose its words, its address and its place in the menu:

| Option | Method | Does |
|---|---|---|
| [Address](../resources/labels-and-urls.md) | `slug` | Change the last part of the URL. |
| [Names](../resources/labels-and-urls.md) | `model_label`, `plural_model_label` | Change what one record and several are called. |
| [Menu label](../resources/labels-and-urls.md) | `navigation_label` | Use another name in the menu. |
| [Icon](../resources/labels-and-urls.md#arranging-the-sidebar) | `navigation_icon`, `navigation_active_icon` | Choose the icon, and another for the open page. |
| [Place](../resources/labels-and-urls.md#arranging-the-sidebar) | `navigation_group`, `navigation_sort`, `navigation_parent_item` | Put the item in a group, in an order or under another item. |
| [Count](../resources/labels-and-urls.md#showing-a-count) | `navigation_badge()` | Show a number beside the item. |
| [No menu item](../resources/labels-and-urls.md#hiding-an-item) | `navigation = false` | Leave the resource out of the menu. |
| [Cluster](../resources/labels-and-urls.md#sharing-a-url-prefix) | `cluster` | Group the resource with other pages. |
| [Record name](../resources/labels-and-urls.md#name-individual-records) | `record_title_attribute`, `record_title()` | Name each record by a column, or in your code. |
| [Headings](../resources/labels-and-urls.md#changing-page-headings) | `page_heading()`, `record_heading()` | Change the title at the top of a page. |
| [Related records](../resources/record-pages.md#linking-to-the-related-records) | `relation_url`, `relation_url_in` | Link to a manager's page of a record. |
| [Second copy](../resources/labels-and-urls.md#registering-the-same-resource-twice) | `configuration`, `configured_table()` | Register the resource again with other settings. |

A resource with a `configuration` has two constructors. `new()` uses the default configuration, and `with_configuration(..)` takes another one. Pass the second to the panel's `configured_resource`, as in `OrderResource::with_configuration(OrderList::Packing)`.

You may read the names back from the `resources` method of [the panel](panel-methods.md#reading-a-panel-in-your-code), which gives the slug, labels, model and title column of each resource. If you have one resource, its `identity()` gives the same.

## Building the pages

These options decide what each page shows:

| Option | Method | Does |
|---|---|---|
| [List](../tables/index.md) | `table()` | Choose the columns, filters and tabs. |
| [Form](../forms/index.md) | `form()` | Choose the fields for creating and editing. |
| [View page](../infolists/index.md) | `infolist()` | Choose what the View page shows. |
| [Lenses](../resources/lenses.md) | `lenses()` | Add other lists of the same records. |
| [Modals](../resources/listing-records.md#simple-resources) | `simple` | Create and edit without leaving the list. |
| [Fewer pages](../resources/index.md#leaving-out-pages) | `without_create_page`, `without_edit_page`, `without_view_page` | Leave out a page. |
| [Width](../resources/listing-records.md#making-room-for-more-columns) | `max_content_width` | Make the pages wider or narrower. |
| [Widgets](../widgets/dashboards.md#resource-widgets) | `header_widgets()`, `footer_widgets()` | Show figures above or below a page. |
| [Next and previous](../resources/viewing-records.md#hiding-the-navigation-buttons) | `without_record_navigation` | Hide the buttons that move through the list. |
| [Save buttons](../forms/drafts-and-autosave.md#keeping-the-buttons-at-the-end-of-the-form) | `without_sticky_form_actions` | Keep the buttons at the end of the form. |
| [Discussions](../panels/collaboration.md#turning-it-on-for-a-resource) | `discussions` | Let your team comment on a record. |
| [Answers in a discussion](../panels/collaboration.md#assistant) | `AiAccess::discussion_fields` | Let the assistant answer there. |

A resource with a form needs a table too. Only a resource with a `store` may leave out its Create, Edit or View page. If you leave out a page, also remove the actions that open it. Your application won't start while an action leads to a missing page.

## Adding actions

These options place [buttons](../actions/index.md) on the pages. If you list your own, the built-in ones aren't added, so include the ones you want to keep:

| Option | Method | Does |
|---|---|---|
| [On each row](../resources/listing-records.md#choosing-actions-for-a-row-or-selection) | `record_actions()` | Replace the default menu, which has Edit and Delete, with your own actions. |
| [On a selection](../resources/listing-records.md#choosing-actions-for-a-row-or-selection) | `toolbar_actions()` | Replace the Delete button for selected records. |
| [Above the list](../resources/listing-records.md#adding-actions-to-the-header) | `index_header_actions()` | Add buttons to the list page. |
| [Above the Create form](../resources/creating-records.md#adding-a-link-above-the-form) | `create_header_actions()` | Add buttons to the Create page. |
| [Above the Edit form](../resources/editing-records.md) | `edit_header_actions()` | Add buttons to the Edit page. |
| [Above a record](../resources/viewing-records.md#adding-actions-above-the-record) | `view_header_actions()` | Add buttons to the View page. |
| [Export](../resources/exporting.md) | `export()` | Let users download the records. |
| [Import](../resources/importing.md) | `import()` | Let users upload records from a file. |
| [Import with a question](../resources/importing.md#asking-for-the-value) | `import()` | Ask for a value that the file doesn't have. |

## Connecting related records

These options show records that belong to another one:

| Option | Method | Does |
|---|---|---|
| [Relation managers](../resources/managing-relationships.md) | `relation_managers()` | Show tables of related records under the form. |
| [Form in a tab](../resources/managing-relationships.md#placing-the-form-in-a-tab) | `relation_managers()` | Show the form and the tables as tabs of one row. |
| [Record pages](../resources/record-pages.md#adding-the-page-to-the-sub-navigation) | `record_sub_navigation()` | Add more pages for one record. |
| [Parent](../resources/nested-resources.md#nesting-a-resource-under-its-parent) | `parent`, `parent_relationship` | Put the resource under a record of another one. |
| [Count on the parent](../resources/nested-resources.md#showing-a-count) | `navigation_badge()` | Show how many records the parent has. |

## Saving records

These options run your code around a save, or change how it works:

| Option | Method | Does |
|---|---|---|
| [Rules](../forms/validation.md#depending-on-the-user-or-the-record) | `rules()` | Check values depending on the user or the record. |
| [Lock](../resources/editing-records.md#locking-the-form) | `form_locked()` | Stop changes to some records. |
| [Extra values](../resources/lifecycle-hooks.md#reading-extra-input) | `input` | Ask for values that aren't columns of the model. |
| [Before the form](../resources/lifecycle-hooks.md#changing-the-values-a-form-shows) | `mutate_before_fill()` | Change the values that the form starts with. |
| [Submitted values](../resources/lifecycle-hooks.md#change-the-forms-values-before-theyre-written) | `mutate_before_create()`, `mutate_before_save()` | Change the values before they are saved. |
| [Before](../resources/lifecycle-hooks.md#running-checks-before-a-write) | `before_create()`, `before_save()`, `before_delete()`, `before_reorder()` | Run a check, and stop if it fails. |
| [After](../resources/lifecycle-hooks.md#working-with-the-saved-record) | `after_create()`, `after_save()`, `after_delete()`, `after_reorder()` | Work with the record once it is saved. |
| [Replace](../resources/lifecycle-hooks.md#replacing-writes) | `create_record()`, `save_record()`, `delete_record()` | Save or delete in a way of your own. |
| [Next page](../resources/creating-records.md#choosing-where-to-go-after-creation) | `create_page_redirect()`, `edit_page_redirect()` | Choose the page that opens after a save. |
| [Message](../resources/creating-records.md#changing-the-confirmation) | `created_notification()`, `saved_notification()` | Change the confirmation, or leave it out. |
| [Transactions](../resources/lifecycle-hooks.md#rolling-back-a-failed-write) | `database_transactions` | Choose another setting than the panel's. |
| [Autosave](../resources/editing-records.md#saving-automatically) | `autosave` | Save the Edit page as the user types. |

Two people may edit the same record. These options decide [what happens then](../resources/editing-records.md#stale-saves), and what the history keeps:

| Option | Method | Does |
|---|---|---|
| [Version](../resources/editing-records.md#counting-saves) | `version` | Count the saves in a column, to notice every conflict. |
| [No check](../resources/editing-records.md#allowing-one-save-to-overwrite-another) | `without_version_check` | Let the last save win. |
| [No history](../resources/activity-log.md#leaving-a-resource-out) | `without_activity_log` | Leave the resource out of the activity log. |
| [Restore](../resources/activity-log.md#restoring-an-earlier-value) | `restorable` | Bring back an earlier value from the log. |

## Finding records

These options put the records in the panel's [global search](../resources/global-search.md):

| Option | Method | Does |
|---|---|---|
| [Fields](../resources/global-search.md#choosing-what-to-search) | `globally_searchable_attributes` | Choose the columns to search. |
| [Whole phrase](../resources/global-search.md#matching-the-whole-phrase) | `split_global_search_terms = false` | Look for the typed text as one phrase. |
| [Each word](../resources/global-search.md#matching-the-whole-phrase) | `split_global_search_terms = true` | Look for each word on its own. This is the default. |
| [Number and order](../resources/global-search.md#limiting-and-ordering-the-results) | `global_search_results_limit`, `global_search_sort` | Limit the results, and place the group among the others. |
| [Closest first](../resources/global-search.md#finding-the-closest-record-first) | `rank_global_search_results` | Put exact matches first, then the ones that start with the search. |
| [Query](../resources/global-search.md#limiting-and-ordering-the-results) | `modify_global_search_query()` | Narrow or order the records. |
| [Title and link](../resources/global-search.md#changing-the-title-and-link) | `global_search_result_title()`, `global_search_result_url()` | Change what a result says and where it leads. |
| [Details](../resources/global-search.md#adding-details) | `global_search_result_details()` | Add facts under the title. |
| [Buttons](../resources/global-search.md#adding-more-links) | `global_search_result_actions()` | Add more links to a result. |

## Working with tenants

These options matter in a panel with [several stores](../users/tenancy.md):

| Option | Method | Does |
|---|---|---|
| [Tenant](../users/tenancy.md#ownership) | `tenant` | Name the model that owns the records. |
| [Owner](../users/tenancy.md#ownership) | `tenant_ownership_relationship` | Choose the relationship that leads to the store. |
| [Shared records](../users/tenancy.md#by-every-store) | `without_tenant_scope` | Show the records in every store. |
| [Subscription](../users/tenant-domains-and-billing.md#choosing-which-pages-need-it) | `requires_tenant_subscription` | Choose another setting than the panel's. |

## Opening the resource to AI and scripts

By default, a resource is closed to the assistant, to [AI apps](../ai-and-api/resource-access.md) and to the [HTTP API](../ai-and-api/http-api.md). In this example, AI may read orders and ship them, and a script may read them. Neither receives the notes:

```rs title="src/admin/resources/orders.rs"
fn record_actions(actions: Actions<Self>) -> Actions<Self> {
    actions.add::<MarkAsShipped>()
}

fn ai() -> AiAccess<Self> {
    AiAccess::read()
        .action::<MarkAsShipped>()
        .without_fields([Order::notes])
        .description("The shop's orders, which the team ships.")
}

fn api() -> ApiAccess<Self> {
    ApiAccess::read().without_fields([Order::notes])
}
```

Add the action to the resource's row actions as well, since a client can only run an action that the resource has.

| Option | Method | Does |
|---|---|---|
| [AI](../ai-and-api/resource-access.md) | `ai()` | Choose what the assistant and AI apps may read, write and run. |
| [HTTP API](../ai-and-api/http-api.md#opening-a-resource) | `api()` | Choose what scripts may read, write and run. |

To send or accept a type of your own, call `representation` or `input` on the access that `api()` returns. See [choosing the fields yourself](../ai-and-api/http-api.md#choosing-the-fields-yourself).

### Serving a resource without pages

If only scripts and AI apps use the records, you may [leave out the table and the form](../ai-and-api/http-api.md#serve-a-resource-without-pages). The resource itself then says what its records look like:

| Option | Method | Does |
|---|---|---|
| What they read | `representation` | Send this type. A resource without pages always needs it. |
| What they send | `input` | Accept this type. You need it to let them create or change records. |

A resource with a table can't have either of these two.

## Using the resource in your code

These methods build a link to a page of the resource:

| Option | Method | Does |
|---|---|---|
| [Pages](../resources/labels-and-urls.md#linking) | `url` | Link to a page. |
| [Another panel](../resources/labels-and-urls.md#choosing-a-panel) | `url_in` | Link to a page of another panel. |
| [Filled form](../resources/labels-and-urls.md#prefill) | `create_url_with` | Open the Create form with values in it. |
| [Action](../resources/labels-and-urls.md#opening-an-action) | `action_url` | Link to the list with the modal of an action open. The link never runs the action. |
| [Run an action](../panels/notifications.md#running-an-action-from-a-notification) | `NotificationAction::run` | Run an action that asks for nothing, from a notification. |
| [Second copy](../resources/labels-and-urls.md#registering-the-same-resource-twice) | `configured_url`, `configured_url_in` | Link to a page of a resource you registered again. |
| [Nested resource](../resources/nested-resources.md#linking-from-elsewhere) | `url` | Name the parent record first. |

An action may ask the resource that lists it to do the work. This one deletes a record as the panel does, then goes back to the list:

```rs title="src/admin/actions/discard.rs"
use std::marker::PhantomData;

use halogen::{
    Action, ActionDefinition, ActionResult, ModelResource, RecordAbility,
    ResourcePage,
};
use laravel::auth::Access;

#[derive(Action)]
pub struct Discard<R>(PhantomData<fn() -> R>);

impl<R: ModelResource> Action for Discard<R> {
    type Model = R::Model;
    type User = R::User;
    type Input = ();

    fn definition(
        definition: ActionDefinition<R::Model, ()>,
    ) -> ActionDefinition<R::Model, ()> {
        definition.requires_confirmation()
    }

    async fn authorize(user: &R::User, record: &R::Model) -> laravel::Result<Access> {
        R::check(user, record, RecordAbility::Delete).await
    }

    async fn handle(
        record: &mut R::Model,
        user: &R::User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        R::delete(user, record).await?;
        let list = R::page_url(ResourcePage::Index)?;
        Ok(ActionResult::success("Discarded.").redirect(list))
    }
}
```

A resource lists it with `actions.add::<Discard<Self>>()`.

Import `halogen::ModelResource` for these methods, which work for a resource with a model:

| Option | Method | Does |
|---|---|---|
| Ask the policy | `check`, `check_create`, `check_export` | Tell whether the user may do something. |
| Link to a page | `page_url` | Link to a page of the resource in the current panel. |
| Delete | `delete` | Delete a record as the panel does, with its hooks and events. |
| Look in the trash | `is_trashed` | Tell whether a record is deleted. |

A resource with `soft_deletes` also has `restore` and `force_delete`, from `halogen::SoftDeletes`.
