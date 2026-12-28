# Error Messages

Find what a message means when your panel doesn't start or its test fails.

## Introduction

Halogen checks your panel before your team opens it. If something can't work, a message names the class to change and says what to do.

Most messages explain themselves. This page helps when you need more background. To find a message, search for a few words of it, and leave out the names from your own code. The tables show only the fixed words, with `…` where a name goes.

### When each check runs

Suppose the form of an order lets your team choose a customer. Halogen checks this field at three moments:

- **While you write the code.** PHPStan knows the columns of your model, so it refuses `$order->custmer`.
- **When the panel is checked.** Halogen knows every resource of the panel, so it tells you if none manages the customers. This runs in the panel's test, in `halogen:cache` and, while `APP_DEBUG` is on, with each request. The test also compares every resource with its tables, and a request looks there for misspelled columns of the resource it opens.
- **When a request arrives.** Only then is the user known, so Halogen checks which customers they may choose.

A mistake of the last kind has no message here. If a field is missing for one user, look at [who may see it](../users/authorization.md#field-authorization), and [test the form](../testing/resources.md#testing-permissions) as that user.

## Reading the report

If the panel can't start, you get every problem at once. Each line describes one problem and says where it is:

```text
The panel can't boot:
- App\Admin\ProductResource::form(): [sku] may be left blank, and its column takes no null: make the field `required()`, or give it a `default()`.
- App\Admin\ProductResource::table() asks for the ability [reorder], which App\Policies\ProductPolicy lacks.
```

Fix them, then run the test again. A few mistakes stop the panel before the others are checked, such as two resources with one address. You then see that message alone.

The installer writes this test. It shows you the same report before you deploy:

```php title="tests/Feature/AdminPanelTest.php"
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

class AdminPanelTest extends TestCase
{
    use InteractsWithPanels, RefreshDatabase;

    // Each field and column against its model, its policy and the migrated tables.
    public function test_the_panel_boots(): void
    {
        $this->assertPanelBoots('admin');
    }
}
```

## Messages of PHPStan

PHPStan reads your resources without running them. This needs Larastan, which `halogen:install` offers to install and sets up for you.

| Message | What to do |
|---|---|
| `Access to an undefined property` … `Columns` | Check the spelling of the column. Larastan reads the columns of a table from your migrations, so a column needs one. |
| `extends generic class Halogen\Resource but does not specify its types` | Name the model above the class of your resource, as in `@extends \Halogen\Resource<Product>`. |

PHPStan also refuses a field that doesn't suit the type of its column, such as a toggle on a name. The message starts with `Parameter #1 $column` and ends with the types that the field expects and the one it was given.

## The panel

### Address and name

| Message | What to do |
|---|---|
| `Two panels have the ID` | Give each panel another name in `Panel::make`. |
| `have the same address` | Give one of the panels another `path` or a `domain`. |
| `No panel has the ID` | Add the panel's provider to `bootstrap/providers.php`. |
| `is no host, such as` | Give `domain` the host alone, without `https://` or a port. |
| `has a home dashboard and a homeUrl()` | Keep only one of the two. |
| `has widgets() and no home to show them on` | Add a [dashboard](../widgets/dashboards.md) with an empty slug. |

### Appearance and components

| Message | What to do |
|---|---|
| `has no module that ssr() renders` | Leave out `ssr`, or choose a renderer that [draws on the server](../shared/renderer-contract.md#render-on-the-server). |
| `which no module of assetModules() lists` | Name the component in the module, with `components` or `pages`. |
| `isn't in the public directory` | Build your frontend, and deploy the files with your application. |
| `names the color` … `which the panel doesn't have` | Register the color on the panel's `colors`. |
| `follows version` … `of the theme contract` | Install the version of the theme that belongs to your version of Halogen. |
| `is no URL that each page of the panel can load` | Give a path that starts with `/`, or a whole address. |
| `scripts and styles that carry its nonce alone` | Serve the script yourself, or load it from an [address that you allow](../production/security.md#allowing-another-address). |

### Menu and clusters

| Message | What to do |
|---|---|
| `leads nowhere` | Give the item a `url` or `urlUsing`. |
| `two items are of` | Keep one link for each page. |
| `navigationItems(): the panel has no` | Add the page or the resource it leads to. |
| `is nested, and its list needs a parent record` | Link to it from the parent's `recordSubNavigation`. |
| `shows in the cluster` | Link to the cluster, not to a page in it. |
| `does nothing in the cluster` | Set the group on the cluster, not on its pages. |
| `is under` … `which the panel hasn't` | Add the parent item to the panel. |
| `which is in another group` | Put the item in the group of its parent. |
| `which is under another itself` | Choose a parent at the top level. A menu has only two levels. |
| `which joins no cluster` | Give the dashboard a slug, so that it isn't the home page. |

### Accounts and services

| Message | What to do |
|---|---|
| `add databaseNotifications() to the panel` | A queued export or import tells its user when it ends, so the panel needs the [bell](../panels/notifications.md#database). |
| `takes its job for lost after` | Raise `retry_after` of the queue's connection. It has to be longer than the job may run. |
| `doesn't use` … `Notifiable` | Add Laravel's `Notifiable` trait to your user model. |
| `doesn't use` … `MultiFactorAuthenticatable` | Add the trait to your user model, and its columns to the table. |
| `doesn't implement` … `MustVerifyEmail` | Implement Laravel's interface on your user model. |
| `doesn't implement` … `HasImpersonation` | Say on your user model [who may act as whom](../users/impersonation.md). |
| `doesn't implement` … `HasSocialLogin` | Say on your user model [how to find the user of an account](../users/social-login.md). |
| `no route named [login]` | Give your own login route the name `login`, or let the panel have its login page. |
| `needs an` `app.url` `that is https` | Set `APP_URL` to an address with a domain. Passkeys don't work on an IP address. |
| `an Excel workbook needs` | Install the version that the message names, or [offer CSV alone](../resources/exporting.md). |

### Files and languages

| Message | What to do |
|---|---|
| `a public disk, where anyone reads them` | Choose a private disk. If anyone may download the files, call `allowPublicFilesDisk`. |
| `has no messages: translate Halogen's` | [Add the language](../panels/languages.md#translations) with `translations`. |
| `name messages that Halogen doesn't have` | Remove or correct these keys. |
| `leave out its own language` | Add the panel's `locale` to its `locales`. |
| `is no language tag` | Use a dash, as in `vi-VN`. |
| `isn't an ISO 4217 code` | Use the three letters of a currency, such as `EUR`. |

### Plugins

| Message | What to do |
|---|---|
| `was built for version` … `of the schema` | Install the version of the plugin that belongs to your version of Halogen. |
| `is added twice` | Add the plugin once. |
| `sets too. Keep one of them` | Two plugins change the same setting. Remove one, or ask its author for a way to turn it off. |
| `which only the application may` | The plugin asks for something that you decide. Set it on the panel yourself if you agree. |

## Actions

| Message | What to do |
|---|---|
| `can't run there: it runs on` | Read the end of the message, which names the places for this action. |
| `has no public handle()` | Add the method that the message shows. |
| `has a handle()` … `doesn't take` | Change the type of the parameter to the one that the message names. |
| `has a handle() that requires` | Remove the parameter, or give it a default. |
| `returns something else than ActionResult` | Return an `ActionResult`, or nothing. |
| `two actions are` | Give one of them another `name`. |
| `binds` … `Give it another key` | Choose another shortcut. The panel uses `mod+k`, `?` and `mod+s` itself, and `j` and `k` on the pages of a record. |
| `has a key binding, which runs nothing on a selection` | Remove the shortcut. An action on selected records can't have one. |
| `acts as the user of a row` | Turn on `impersonation` on the panel, and use the action on the resource of your users. |
| `takes one` | A policy method that decides about a page takes only the user. Remove its record. |
| `names a column of` … `A modal's field fills the action's input` | Take the column from the first argument of the function, not from the model. |

## Resources

### Names, addresses and policies

| Message | What to do |
|---|---|
| `isn't in kebab case` | Use small letters, digits and single dashes, as in `media-files`. |
| `has the slug` | Give one of the two resources another `#[Slug]`. |
| `answers in its place` | A parent class has the method, so the attribute on your class does nothing. Override the method instead. |
| `has no group and no sort` | A page of a record only takes an `icon` in `#[Navigation]`. |
| `has no policy, so the panel lets nobody reach it` | Write a [policy](../users/policies.md) with `php artisan make:policy`. |
| `asks for the ability` … `lacks` | Add this method to the policy. |
| `names no model` | The name of the resource leads to no model in `App\Models`. Rename the resource, or declare the model on it, as in `protected string $model = Product::class;`. |
| `is a column of a relation` | Pass it to `relationship` instead of `make`. If the builder has no such method, it only takes columns of the model itself. |
| `is a column of the model itself` | Pass it to `make` instead of `relationship`. |
| `is a relation` | Name a column of the related model, as in `$order->customer->name`. |
| `is a string. Take the column` | Read the column from the variable that your method receives, as in `$product->name`. |
| `but the resource's model is` | Take the column from the variable that your method receives. |
| `opens the page that` … `leaves out` | Remove the action, or keep the page. |
| `Delete buttons share one URL` | Give the Delete button of the row and of each page [the same function](../resources/lifecycle-hooks.md#changing-one-action). |

### Related records

A field or a table that shows records of another model needs a resource for that model. The resource decides which of them a user may see.

| Message | What to do |
|---|---|
| `the panel has no resource of` | Add a resource for this model to the panel. |
| `declares no relation` | Give the relation's method its return type, as in `category(): BelongsTo`. |
| `would tell what` … `hides` | The related model hides this column from its JSON. Show another column, or take it off `$hidden`. |
| `opens a form or a table of its options` | Remove `createOptionForm`, `editOptionForm` and `tableSelect`. A page and a filter can't open them. |
| `opens a table of its options` | Remove `tableSelect`. An item and a modal can't open the table. |
| `opens an option form of` … `nested under a parent` | Remove the form. A nested record needs a parent, which this form doesn't know. |
| `edits the related record, and a field writes` | Keep the fields of the related record, or the field that chooses it. Don't use both. |
| `two relation managers are of` | Show each relation once. |
| `needs` … `a join table` | Use `AttachAction` and `DetachAction` only for records that are linked through a table of their own. |

### Nested resources

| Message | What to do |
|---|---|
| `is nested through` … `Name a BelongsTo relation` | Return a relation that leads to one parent. |
| `the panel has no resource of them` | Add the resource of the parent. |
| `which is nested itself` | Choose a parent that isn't nested itself. |
| `writes the parent of a nested record` | Remove the field. Halogen takes the parent from the address. |
| `are under a record of` | Pass the parent when you link to the list, as in `indexUrl(parent: $order)`. |

## Pages and dashboards

| Message | What to do |
|---|---|
| `has no public mount()` or `submit()` | Add the method that the message shows. |
| `has a submit()` … `doesn't take` | Change the type of the parameter to the one that the message names. The same goes for `mount`, `heading` and `redirectUrl`. |
| `returns something else than Notification` | Return a `Notification`, or nothing. |
| `component() names` | Give the name of your own component. It can't start with `Halogen/`. |
| `and the page saves nothing. Extend FormPage` | Let the page extend `FormPage`, or remove the field's hook. |
| `takes a value that its field has no default for` | Give the filter a default, or let the property be `null`. |
| `is placed with on()` | Remove `on`, which is only for the pages of a resource. |
| `are both` … `on one page` | Two widgets have one name. Return another from `name`. |

## Tenants

| Message | What to do |
|---|---|
| `the` … `panel has no tenants` | Set the tenant model with `tenant` before the other tenant methods. |
| `doesn't say whose its records are` | [Say who owns the records](../users/tenancy.md#ownership). Return `false` from `isScopedToTenant` only if every store shares them. |
| `no resource of the panel says which tenant owns` | Add the resource of the owner to the panel. |
| `belong to parents that lead back to it` | Two resources own each other. Give one of them a column for the store. |
| `writes the record's tenant` | Remove the field. Halogen fills it in. |
| `needs to implement` … `HasTenants` | Say on your user model [which stores a user belongs to](../users/tenancy.md). |
| `is no host with one label for the tenant` | Write the domain as `{tenant}.example.com`. |
| `nothing knows whether it has` | Set `tenantBillingProvider`, which knows who has paid. |

## Forms

| Message | What to do |
|---|---|
| `may be left blank, and its column takes no null` | Make the field `required`, or give it a `default`. If the column may be empty, make it nullable in a migration. |
| `takes` … `and the column holds` | Choose a field for this type, or give the model a cast. A `Toggle` needs a boolean, for example. |
| `has no column` | If the message ends with `Did you mean`, check the spelling. Otherwise run your migrations, or correct the name. |
| `two fields write` | Keep one of the two, or show each on another page with `visibleOn`. |
| `so the form never settles` | Two fields wait for each other, such as when each is visible only while the other is filled. Remove one of the [conditions](../forms/conditional-fields.md). |
| `has a rule that reads` | Add the field that the rule compares with. |
| `which the form has no field of` | A select depends on another field. Add that field to the form. |
| `asks the server as the user fills it in` | Remove `afterStateUpdated`. A filter has no form to change. |
| `the save button` … `sets nothing` | Give the [save button](../resources/drafts-and-publishing.md) a field with `set`. |
| `the save button` … `which the form has no field for` | Add the field to the form. If your team shouldn't see it, use `Hidden`. |
| `two save buttons are` | Rename one of the two buttons. |
| `saveButtons() save a record` | Remove them. Only the form of a resource or a relation manager saves a record. |

## Infolists

| Message | What to do |
|---|---|
| `runs only where the table's recordActions()` | Add the action to `recordActions` or `viewHeaderActions` as well. |
| `holds a field, which only a form fills in` | Show the value with an entry. |
| `has visibleUsing() or lazy()` | Use `visibleWhen` in a form. These two read a saved record. |

## Tables

| Message | What to do |
|---|---|
| `two columns are` | Show each column once. For the same value in another form, use `TextColumn::computed` with a name of its own. |
| `two filters are` | Give one of them another name. |
| `through the form's field of that column` | Add a field for this column to the form, since an editable column uses its rules. |
| `which isn't among recordActions()` | Add the action to `recordActions` as well. |
| `isn't among the list's header actions` | Add the action to `indexHeaderActions` as well. |
| `a list that pages by cursor` | Sort by a column of the table itself that is never empty, or number the pages. |
| `has no index to read` | Make a text column searchable before you choose the full-text search. |
| `finds nothing, as` | Remove the filter for the trash, or add Laravel's `SoftDeletes` to the model. |
| `peeks at a` | Add an `infolist` to the resource of the related model. |

## Exports and imports

| Message | What to do |
|---|---|
| `is no field that the form writes` | Add a field for the column to the form, since a row is saved through it. |
| `updateOnly() needs resolveRecord()` | Say how to find the record of a row. |
| `which the import has no column of` | Import the column that finds the record. |
| `has a fallback(), which only a relationship's column takes` | Remove the fallback. |
| `two formats are` | Offer each format once. |
| `a queue keeps neither a file nor a password` | Remove this field from the options of the export. |
