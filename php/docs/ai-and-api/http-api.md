# HTTP API

Let scripts read and change your records over HTTP, with the rules your panel already has.

## Introduction

The HTTP API lets a script work with the records of your panel. A warehouse system, for example, could read the open orders every morning and mark them as shipped. To turn it on, use the panel's `api` method:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Api\Api;

->accessTokens()
->api(Api::make());
```

The API is then at `/admin/api`. By default, every resource in it is closed, and you open the operations you need on each resource.

A script signs in with an [access token](access-tokens.md) or through [OAuth](oauth.md). Add at least one of them. Without one, the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on. The tokens need the `laravel/sanctum` package. The request runs as the user who owns the token, so your [policies](../users/authorization.md) and validation rules apply.

## Opening a resource

In the resource's `api` method, you choose what scripts may do. Here, a script may read and edit orders and ship them, but not create or delete them:

```php title="app/Admin/OrderResource.php"
use App\Admin\Actions\MarkAsShipped;
use App\Admin\Actions\MarkSelectedAsShipped;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Columns;

public function api(Columns $order): ApiAccess
{
    return ApiAccess::read()
        ->update()
        ->action(MarkAsShipped::class)
        ->bulkAction(MarkSelectedAsShipped::class)
        ->withoutFields([$order->user_id])
        ->description("The customers' orders, which the warehouse ships.");
}
```

The methods work like those that [open a resource to AI](resource-access.md), but the two are separate. Opening an operation to one doesn't open it to the other.

- Start from `ApiAccess::read` to open the list and the records, or from `ApiAccess::none` to open nothing.
- Add `create`, `update` and `delete` for the writes you need. Before you open `delete`, the resource needs a delete button on its rows or its record pages.
- Add `action` or `bulkAction` for each action. The resource must also show it to your team. The action that [copies a record](../actions/built-in-actions.md#copying-a-record) stays in the panel, so open the create instead.
- Leave columns out with `withoutFields`. Scripts can't read, write, sort or filter by them. If you leave out a foreign key, its relationship goes too.
- Say what the resource holds with `description`. The text appears in the [API's description](#export-the-api-description).

A closed operation answers with a `404`, as if it didn't exist.

### Linking related records

To let scripts change which records belong together, open the [relation manager](../resources/managing-relationships.md) with the `relationManager` method. Here, a script may add tags to a product and remove them:

```php title="app/Admin/ProductResource.php"
use App\Admin\RelationManagers\ProductTags;

public function api(Columns $product): ApiAccess
{
    return ApiAccess::read()->relationManager(ProductTags::class);
}
```

The same rules apply as when you [open a manager to AI](resource-access.md#linking-related-records).

### Choosing the fields yourself

By default, a script reads the columns and entries of your table and View page, and writes the fields of your form. If the panel changes, the API changes with it. For a partner who needs a fixed format, you may write a type for each direction instead. These let a marketplace read four values and write the price:

```php title="app/Api/ProductFeedItem.php"
final readonly class ProductFeedItem
{
    public function __construct(
        public string $sku,
        public string $name,
        public string $price,
        public bool $inStock,
    ) {}
}
```

```php title="app/Api/PriceUpdate.php"
use Halogen\Action\Input;

final readonly class PriceUpdate implements Input
{
    public function __construct(public string $price) {}
}
```

Then pass them to the `representation` and `input` methods:

```php title="app/Admin/ProductResource.php"
use App\Api\PriceUpdate;
use App\Api\ProductFeedItem;
use App\Models\Product;

public function api(Columns $product): ApiAccess
{
    return ApiAccess::read()
        ->update()
        ->representation(fn (Product $product): ProductFeedItem => new ProductFeedItem(
            $product->sku,
            $product->name,
            $product->price,
            inStock: $product->stock > 0,
        ))
        ->input(fn (PriceUpdate $update): array => ['price' => $update->price]);
}
```

The form's rules still check what comes in. A script must send every required value of the input, even when it changes only one. Lists leave out the records the user may not view.

Each closure must declare the type of its class: `representation` the one it returns, and `input` the one it takes. A script reads the public properties of the first. The array that `input` returns holds the form's values by field.

:::warning
Halogen removes a value only if it has the same name as a column you left out or the user can't see. It can't recognize a private value under another name, or one you calculate from it. Leave such values out of your type.
:::

## Configuring the API

### Limiting requests and turning on search

These methods belong to the API itself:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Api\Api;

return $panel->api(
    Api::make()
        ->search()
        ->rateLimit(300)
        ->writeRateLimit(60),
);
```

By default, each user may send 120 requests per minute with all their tokens together, and 30 of those may write or run an action. To change these numbers, use `rateLimit` and `writeRateLimit`. One network may send 600 requests per minute. If you let a user send more than that, one network may send as many as the user.

The `search` method opens the panel's [global search](../resources/global-search.md) at `/admin/api/search?search=anna`. It is off by default, and allows 60 searches per minute for each user. It leaves out resources that hide fields from the API or that have a `representation`.

### Running an action of a page or the panel

For an action that belongs to no resource, use the API's `action` method, as shown under [actions outside a resource](resource-access.md#open-an-action-outside-a-resource). A script runs it at `POST /admin/api/actions/{action}` and sends only the `input`. The token must allow actions on every resource.

## Sending requests

Each request carries the token in the `Authorization` header. The paths below start at `/admin/api`.

In a [panel with tenants](../users/tenancy.md), the API is only at each tenant's address, such as `/admin/north-shop/api`. If each tenant has its own host, it is at `/admin/api` on that host. A [nested resource](../resources/nested-resources.md) comes after its parent, as in `/customers/7/orders`.

### Reading records

This request reads the orders of the **Pending** tab, with the highest total first:

```sh
curl -H "Authorization: Bearer $SHOP_TOKEN" \
  'https://shop.example.com/admin/api/orders?tab=pending&sort=-total'
```

These parameters shape a list:

| Parameter | Does |
|---|---|
| `tab` | Chooses one of the list's tabs. |
| `lens` | Chooses a [lens](../resources/lenses.md) in place of a tab. |
| `search` | Searches the searchable columns. |
| `filter[name]` | Applies one of the table's filters. |
| `sort` | Sorts by up to five columns. Put `-` before a column to reverse it. |
| `group`, `summaries=true` | Groups the records and adds the totals of the table. |
| `per_page` | Sets the size of a page, from 1 to 50. By default, it is your table's own. |
| `page`, `cursor` | Chooses the page. Follow `next_page_url` to read on. |
| `locale` | Shows [translatable columns](../forms/translatable-fields.md) in one of the languages you write in. |

A request with both `tab` and `lens` answers with a `422`, and so does one with a parameter that isn't in this table or a value that a filter can't read. A field of a filter's form that the token's user doesn't see counts as one that isn't there. The tab, filters and group that your team sees by default don't apply here. A script asks for what it wants.

To read one record, use its key in the address, as in `GET /orders/10263`. This works even if the resource has no View page. A field the user can't see is missing from the answer, while an empty one is `null`.

### Downloading files

A file reads as an address. One on a public disk has its public URL. One on a [private disk](../forms/file-upload.md#visibility) has an address of the API:

```json
{
  "name": "Linen shirt",
  "manual": "https://shop.example.com/admin/api/products/linen-shirt/files/manual"
}
```

To download the file, call the address with the token:

```sh
curl -H "Authorization: Bearer $SHOP_TOKEN" -o manual.pdf \
  https://shop.example.com/admin/api/products/linen-shirt/files/manual
```

The token needs the `read` scope, and its user must be able to view the record and see the field. In a list, a record that the user can't view has `null` in place of a private image. The same goes for a private file of a related record that its own policy keeps from the user.

You may also write the address yourself. Put `files` and the field's name after the record's address. If a field holds a list of files, add the position of the one you want, starting from 0. For a file in a list of items, add the item's position first:

| Address | Downloads |
|---|---|
| `/products/linen-shirt/files/manual` | The product's manual |
| `/products/linen-shirt/files/images.0` | The first of its images |
| `/events/12/files/speakers.1.photo` | The photo of the second speaker |

An address names a place in the record. It downloads the file that is there when you call it.

If your resource has an [infolist](../infolists/index.md), a script can download the files of its file and image entries. Otherwise, it can download those of the form's file fields. It can also download the images of the list's columns. The [OpenAPI document](#export-the-api-description) lists the fields of each resource. A resource with a `representation` has no files to download.

The answer is always a download, with the name that the file had when it was uploaded if [the record keeps it](../forms/file-upload.md#keeping-file-names). To read a part of a large file, send a `Range` header, which works on a local disk. If the field is empty, or the file is gone from the disk, the answer is a `404`.

### Writing records

| Request | You send | You get |
|---|---|---|
| `POST /orders` | The fields as JSON | `201` with the record, and its address in `Location` |
| `PATCH /orders/10263` | The fields to change | `200` with the record, or `204` if the user can no longer see it |
| `DELETE /orders/10263` | Nothing | `204` |

To get the record back, the token needs the `read` scope. Without it, a `POST` answers with an empty `201` and a `PATCH` with a `204`.

Someone else may edit a record between your script's read and its write. To notice this, use the version in the `ETag` header, which you get when you read a single record. A list doesn't have this header. When you change or delete the record, send the value back in `If-Match`, exactly as you got it and with its quotes:

```sh
curl -X PATCH https://shop.example.com/admin/api/orders/10263 \
  -H "Authorization: Bearer $SHOP_TOKEN" \
  -H "Content-Type: application/json" \
  -H 'If-Match: "WyIxMDI2MyIsM10"' \
  -d '{ "shipping_country": "Canada" }'
```

If the version is out of date, the answer is a `412` with the current version, and with the current record if the token may read it. Without the header, it is a `428`. To write whatever the version is, send `If-Match: *`. If the resource [doesn't check versions](../resources/editing-records.md), you don't need the header at all.

Some proxies and CDNs change the `ETag` when they compress an answer: `"x"` becomes `W/"x"` or `"x-gzip"`. Halogen doesn't accept such a version, so your script gets a `412` for a record that nobody changed. If this happens, turn off compression for the API's path in your proxy, or send `Accept-Encoding: identity` when you read the record.

To keep the files within a list of items, send the list back with the addresses that you read. An address works in the field that gave it, in any item. One of another field or record answers with a `422`. With `If-Match: *`, it stands for the file that is in its place when the write runs.

To remove a file, send `[]` in its place. A `null` keeps the file of a related record. The items of a JSON list have no key, so if one of them has `null` and the list would lose a file, the answer is a `422`.

If your form requires something a script can't send, such as a file, a `POST` answers with a `422` that names the field. Your team can still create the record in the panel.

You may also send the version in `If-None-Match` when you read. If nothing changed, the answer is an empty `304`.

### Running actions

Send the records in `selection` and the values of the modal in `input`. This body goes to `POST /orders/actions/mark-as-shipped` and ships one order:

```json
{ "selection": { "keys": ["10263"] }, "input": {} }
```

What you send in `selection` depends on the action:

- For a bulk action, list several keys. To run it on every match, send `"all": true`, and narrow it with `search`, `filters`, `except` and either `tab` or `lens`.
- For an action on the whole resource, leave out `selection` or send an empty one. If you name records, the answer is a `422`.

A bulk action always needs `selection`. Without it, the answer is a `422` that names `selection`. If the selection is empty or nothing matches it, the answer is a `200` with an empty list of records, and nothing runs.

If the body or `input` has a member that the action doesn't know, the API ignores it.

An action that [checks versions](../actions/results-and-undo.md#requiring-the-version-the-user-saw) needs `If-Match` too, with one version for each key or `*`. For such an action, list the keys, because `"all": true` is refused. Any other bulk action may take as many records as the table's [own limit](../actions/bulk-actions.md#limiting-the-selection), or up to 100,000 if it runs in the background.

The answer has the action's result in `data`. What happened to each record is in `records`: `succeeded`, `rejected`, `failed` or `notAttempted`. Check them even when the status is `200`. An outcome has the record's `title` if the token has the `read` scope and its user may view the record.

A few things differ from the panel:

- The API doesn't ask for confirmation. The request itself confirms the action.
- An action that asks for the user's password answers with a `423`.
- An action that returns a download answers with a `406`, unless it runs on the queue.
- An action that needs a file from the user answers with a `406`.
- An action that [shows a value once](../actions/results-and-undo.md#revealing-values) answers with a `406`.

A [queued action](../actions/queued-actions.md) answers with a `202`. Its `Location` header gives an address, such as `/runs/{id}`, which you read from time to time. The `status` is `queued` until it becomes `finished` or `cancelled`, and `progress` is the percentage that is done. If the action makes a file, its user finds it in the panel's bell.

### Changing links between records

Send the keys of the related records in `keys` to the relationship's address, such as `/products/linen-shirt/relationships/tags`. `POST` attaches or associates them, and `DELETE` detaches or dissociates them. If a link holds values of its own, send them in `input`. The token needs the `write` scope.

### Handling errors

An error has the type `application/problem+json` and one of these statuses:

| Status | What to check |
|---|---|
| `400` | The JSON isn't valid. |
| `401` | The token is missing, expired or revoked. |
| `402` | The tenant needs a [subscription](../users/tenant-domains-and-billing.md#billing). |
| `403` | The token lacks a scope, or the policy refuses the user. |
| `404` | The address is wrong, the operation is closed, the user can't reach the record, or the field holds no file. |
| `409` | The application refuses the write or the action right now. `detail` says why, such as other records that still use the one you delete. |
| `412`, `428` | The version is out of date or missing. |
| `413` | The body is larger than 4 MiB. |
| `422` | A value is wrong. `errors` points to it, as in `/input/note`. |
| `429` | There were too many requests. Wait for the seconds in `Retry-After`. |

## Serving a resource without pages

Some records are only written by other systems, so nobody needs a list or a form for them. You may leave both out, and give the resource a type to read and a type to write:

```php title="app/Api/CouponCode.php"
final readonly class CouponCode
{
    public function __construct(public string $code, public int $percentOff) {}
}
```

```php title="app/Api/IssuedCoupon.php"
use Halogen\Action\Input;

final readonly class IssuedCoupon implements Input
{
    public function __construct(public string $code, public int $percent_off) {}
}
```

```php title="app/Admin/CouponResource.php"
use App\Api\CouponCode;
use App\Api\IssuedCoupon;
use App\Models\Coupon;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\ResourceWithoutPages;
use Illuminate\Database\Eloquent\Model;

/** @extends ResourceWithoutPages<Coupon> */
final class CouponResource extends ResourceWithoutPages
{
    protected ?string $input = IssuedCoupon::class;

    public function represent(Model $coupon): CouponCode
    {
        return new CouponCode($coupon->code, $coupon->percent_off);
    }

    public function rules(?Model $coupon): array
    {
        return [
            'code' => ['max:20'],
            'percent_off' => ['between:1,90'],
        ];
    }

    public function tenantOwnershipRelationship(Columns $coupon): Relation
    {
        return $coupon->store;
    }

    public function api(Columns $coupon): ApiAccess
    {
        return ApiAccess::read()->create()->update();
    }
}
```

The resource extends `ResourceWithoutPages`. Its `represent` method returns what a script reads, and `$input` names the class that a script writes. Name the parameters of that class after the columns, because they fill the model directly. These records have no version, so the last write wins.

There is no form to check the values, so the rules come from the input's types and the resource's own `rules`. A script must send every value on each write.

:::warning
A select on a form refuses a record of another store, but there is no form here. If the input holds the key of a related record, check that the record exists and belongs to the current tenant. Without this rule, a script may link to a record that its user can't see.
:::

For example, a redemption belongs to a coupon, so it accepts only the coupons of the current store:

```php title="app/Admin/RedemptionResource.php"
use App\Models\Store;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Validation\Rule;

public function __construct(private readonly CurrentTenant $store) {}

public function rules(?Model $redemption): array
{
    $store = $this->store->get();

    return [
        'coupon_id' => [Rule::exists('coupons', 'id')->where('store_id', $store instanceof Store ? $store->id : null)],
    ];
}
```



## Serving a panel without pages

If a whole panel is for programs, turn off its pages with the `withoutUi` method. It then serves the API, the [MCP server](mcp-server.md) or both:

```php title="app/Providers/IntegrationsPanelProvider.php"
use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use Halogen\Api\Api;
use Halogen\Panel;
use Halogen\PanelProvider;

final class IntegrationsPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('integrations')
            ->withoutUi()
            ->accessFor('open-admin')
            ->accessTokens()
            ->api(Api::make())
            ->resources([
                OrderResource::class,
                CustomerResource::class,
                OrderItemResource::class,
                ProductResource::class,
                CategoryResource::class,
                TagResource::class,
            ]);
    }
}
```

Such a panel has no login page. It also can't have a renderer, pages, widgets, a menu or account features, OAuth or the assistant. If you add one of them, the panel doesn't start and tells you which.

Without a profile page, users can't create their own tokens. [Create a token in code](access-tokens.md#creating-a-token-in-code) for them instead.

## Exporting the API description

Many tools can write a client for you from a description of the API. A script with a token may read it at `/admin/api/openapi.json`, in the OpenAPI 3.1 format. You may also save it from your application:

```sh
php artisan halogen:openapi --panel=admin --output=openapi.json
```

To print it, leave out `--output`. You need `--panel` only if the ID of your panel isn't `admin`.

## Testing the API

Write a test that reads a record as one of your users. This one proves that staff can read an order with a read token:

```php title="tests/Feature/ApiTest.php"
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Schema\AiScope;
use Tests\TestCase;

it('gives the warehouse an order', function () {
    /** @var TestCase $this */
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    $order = Order::query()->firstOrFail();
    $token = app(AccessTokens::class)->create('admin', $staff, 'Warehouse', Grant::make(AiScope::Read));

    $this->withToken($token->plainText)
        ->getJson("/admin/api/orders/{$order->number}")
        ->assertOk()
        ->assertJsonPath('number', $order->number);
});
```

You may read more about such tests on the [testing page](../testing/plugins-and-apis.md).

## Available methods

You set the first four rows once for the panel, and the others on each resource.

| Option | Method | Does |
|---|---|---|
| API | `Panel::api`, `Api::make` | Adds the API to the panel. |
| Limits | `Api::rateLimit`, `Api::writeRateLimit` | Change the 120 requests and 30 writes per minute. |
| Search and actions | `Api::search`, `Api::action` | Open the global search, or an action of a page or the panel. |
| No pages | `Panel::withoutUi` | Serves the panel to programs only. |
| Resource access | `Resource::api` | Sets what scripts may do. |
| Starting point | `ApiAccess::none`, `ApiAccess::read` | Opens nothing, which is the default, or reading. |
| Writes | `create`, `update`, `delete` | Opens each operation separately. |
| Actions | `action`, `bulkAction` | Opens an action of the resource. |
| Relationships | `relationManager` | Opens linking and unlinking related records. |
| Hidden fields | `withoutFields` | Keeps columns out of the API. |
| Description | `description` | Describes the resource in the OpenAPI document. |
| Your own format | `representation`, `input`, `ResourceWithoutPages` | Sets the type that scripts read, and the one they write. |
