# Testing Plugins & APIs

Test a plugin, the MCP server and the HTTP API, and script what the assistant's model answers.

## Introduction

A plugin, a script and an AI client each reach your panel in their own way. Halogen has helpers for all three, so your tests need no browser and no real AI model.

For a plugin, start with one check. It tells you whether the plugin fits the panel:

```php title="tests/Feature/StockAlertsPluginTest.php"
use Tests\TestCase;

it('checks the Stock alerts plugin', function () {
    /** @var TestCase $this */
    $this->assertPluginConforms('stock-alerts', resource_path('js/halogen'));
});
```

The helper starts your `admin` panel with the plugin, and checks that the plugin's files were built for your version of Halogen. It also compares the values of the plugin's components with their schema files.

The second value is the directory of these schema files. If a component has no file there, the test fails. If the plugin has no components of its own, leave this value out.

Install the package that reads the schema files. A plugin with [its own repository](../plugins/publish-a-plugin.md) has it already:

```sh
composer require opis/json-schema --dev
```

With this package, the other helpers also check that each page has the shape that the browser expects.

## Testing a plugin

### Using a panel of your own

A plugin may need a panel with certain settings or tenants. Build that panel in the test:

```php title="tests/SuppliersPanelProvider.php"
use App\Admin\Plugins\StockAlerts;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Schema\RenderHook;

final class SuppliersPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('suppliers')
            ->path('suppliers')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->plugins([StockAlerts::make()->renderHook(RenderHook::SidebarNavStart)]);
    }
}
```

```php title="tests/Feature/SuppliersPanelTest.php"
use Tests\SuppliersPanelProvider;
use Tests\TestCase;

it('checks the plugin in the suppliers panel', function () {
    /** @var TestCase $this */
    app()->register(SuppliersPanelProvider::class);

    $this->assertPluginConforms('stock-alerts', resource_path('js/halogen'), panel: 'suppliers');
});
```

### Testing a plugin without an application

If a plugin has [its own repository](../plugins/publish-a-plugin.md), there is no application around it. Build a small one in the test:

```php title="php/tests/TestCase.php"
use Acme\Announcements\AnnouncementsServiceProvider;
use Halogen\HalogenServiceProvider;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\ServiceProvider;
use Inertia\ServiceProvider as InertiaServiceProvider;
use Orchestra\Testbench\TestCase as Testbench;

abstract class TestCase extends Testbench
{
    use InteractsWithPanels, RefreshDatabase;

    /** @return list<class-string<ServiceProvider>> */
    protected function getPackageProviders($app): array
    {
        return [
            InertiaServiceProvider::class,
            HalogenServiceProvider::class,
            AnnouncementsServiceProvider::class,
            AdminPanelProvider::class,
        ];
    }
}
```

```php title="php/tests/AdminPanelProvider.php"
use Acme\Announcements\Announcements;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Illuminate\Support\Facades\Gate;

class AdminPanelProvider extends PanelProvider
{
    public function register(): void
    {
        $this->booting(fn () => Gate::define('open-admin', fn (Colleague $user): bool => true));
    }

    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->plugins([Announcements::make()]);
    }
}
```

[Testbench](https://packages.tools/testbench) builds the application, and starts the service providers in the list. If you create your plugin with `make:halogen-plugin`, it writes both files for you.

Your plugin may ask something of the user, such as who may publish. If so, write a user model of your own, which needs no table:

```php title="php/tests/Colleague.php"
use Acme\Announcements\AnnouncementsUser;
use Illuminate\Foundation\Auth\User;

/**
 * @property int $id
 * @property bool $edits
 */
class Colleague extends User implements AnnouncementsUser
{
    protected $guarded = [];

    public function canPublishAnnouncements(): bool
    {
        return $this->edits;
    }
}
```

```php title="php/tests/AnnouncementsTest.php"
class AnnouncementsTest extends TestCase
{
    public function test_the_plugin_conforms(): void
    {
        $this->assertPluginConforms('announcements');
    }

    public function test_a_reader_opens_the_list_and_publishes_nothing(): void
    {
        $this->actingAs(new Colleague(['id' => 1, 'edits' => false]));

        $this->get('/admin/announcements')->assertOk();
        $this->get('/admin/announcements/create')->assertForbidden();
    }

    public function test_an_editor_publishes(): void
    {
        $this->actingAs(new Colleague(['id' => 2, 'edits' => true]));

        $this->get('/admin/announcements/create')->assertOk();
    }
}
```

### Testing a component

Each [custom component](../customization/custom-components.md) has a schema file, which describes the values that it receives. This test compares the values with the file:

```php title="tests/Feature/StockStepperTest.php"
use App\Admin\ProductResource;
use App\Enums\Role;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('gives the stepper what its schema describes', function () {
    /** @var TestCase $this */
    actingAs(User::factory()->create(['role' => Role::Admin]));

    $this->panel()->resource(ProductResource::class)->create()
        ->assertCustomProps('StockStepper', resource_path('js/halogen/stock-stepper.schema.json'));
});
```

The test opens the page, so it also covers a value that you compute on each request.

### Testing records of your own

A resource may read its records from [a store that you write](../resources/custom-data-sources.md). Shop has one for the rates of its carriers. In the test, describe what the store holds:

```php title="tests/Feature/RateCardsTest.php"
use App\Stores\RateCards;
use Halogen\Testing\StoreFixtures;
use Illuminate\Support\Facades\Http;
use Tests\TestCase;

function rateCards(): StoreFixtures
{
    return new StoreFixtures(
        ['dhl-express', 'ups-ground', 'usps-priority'],
        search: ['ground', ['ups-ground']],
        sort: 'zone',
        outside: 'fedex-freight',
    );
}

it('keeps the rate cards as a record store does', function () {
    Http::fake(['shipping.example.com/rates' => Http::response([
        ['service' => 'usps-priority', 'zone' => 'domestic', 'contract' => true],
        ['service' => 'dhl-express', 'zone' => 'world', 'contract' => true],
        ['service' => 'fedex-freight', 'zone' => 'world', 'contract' => false],
        ['service' => 'ups-ground', 'zone' => 'domestic', 'contract' => true],
    ])]);

    TestCase::assertStoreConforms(new RateCards, rateCards());
});
```

Pass the store and this description to `assertStoreConforms`. The helper lists, searches and sorts the records, and checks each answer. The `outside` key belongs to a record that this user must never see.

If your store also saves records, describe the values to save with `create` and `update`. If its records have versions, the helper also checks that the store refuses a stale save.

### Testing a renderer, a theme or icons

If you wrote a renderer, pass its class to `assertRendererConforms`, which checks the files that it ships.

This check doesn't draw anything. The [renderer contract](../shared/renderer-contract.md) says how to test what the renderer shows.

For a [theme](../customization/themes.md#testing-the-theme), use `assertThemeConforms`. For a set of icons, use `assertIconSetConforms`. Pass it the set that you add to the panel, such as `PhosphorIcons::make()`.

### Replacing a service

A plugin may bring a service that Halogen calls. In a test, you may use a fake instead. Give the fake to Laravel in place of the real service.

**A search of your own.** Create the fake with an ID and a label, as in `FakeGlobalSearchProvider::make('help', 'Help')`. Then:

- Add what every search finds with `result`, which takes a title and an address. Give the fake to Laravel with `$this->swap(HelpCenter::class, $help)`, where `HelpCenter` is the class that your panel names.
- Search the panel with `$this->panel()->globalSearch('refund')`, and check the titles with `assertGlobalSearchProviderResults`.
- Check what the user searched for with `assertSearched`, or that they searched for nothing with `assertNothingSearched`. To read every search, use `searches`.

**The store of translated values.** Create the fake with `FakeTranslations::make()`, and name the translated columns with `translates`. If a value is missing in one language, `fallback` names the language to show instead. Give the fake to Laravel in place of the class that you passed to `translationDriver`. On the model, cast each translated column to an `array`.

**The company login of an AI client.** Create it with `FakeIdentityProvider::make`, the address of the company login and the ID of its key. Then:

1. Call `publishKeys` with the address of the company's keys. Laravel's HTTP client then answers this address with the fake's own keys, which `jwkSet` returns.
2. Sign the user's details with `idJag`, and send the result to the panel as the client would.

## Testing the MCP server

### Reading with a token

An AI client may do only what its [access token](../ai-and-api/access-tokens.md) allows. This test creates a token that reads orders, then checks which tools the client gets:

```php title="tests/Feature/McpTest.php"
use App\Enums\Role;
use App\Models\User;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Events\AccessTokenCreated;
use Halogen\Schema\AiScope;
use Illuminate\Support\Facades\Event;
use Tests\TestCase;

it('lists the orders for staff with a token that reads', function () {
    /** @var TestCase $this */
    Event::fake([AccessTokenCreated::class]);
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    $grant = Grant::make(AiScope::Read)->only(['orders']);
    $token = app(AccessTokens::class)->create('admin', $staff, 'Test token', $grant);
    Event::assertDispatched(AccessTokenCreated::class, fn (AccessTokenCreated $event): bool => $event->actor === (string) $staff->id);

    $client = $this->panel()->mcp($token->plainText);

    $tools = $client->tools();
    expect($tools)->toContain('describe-resources', 'list-records')
        ->and(array_intersect($tools, ['update-record', 'run-action']))->toBe([]);
    $client->tool('list-records', ['resource' => 'orders'])
        ->assertJsonPath('result.isError', false)
        ->assertJsonPath('result.structuredContent.resource', 'orders');
});
```

Pass the token to `mcp`, which returns a client. Its `tools` method lists the names of the tools, and `tool` runs one of them. Check what a tool answers with Laravel's JSON assertions. The data is in `result.structuredContent`, and the text that the model reads is in `result.content`.

Text that a customer wrote may try to give orders to the AI model, so Halogen marks it as untrusted. Check that `result.content.0.text` says so.

### Confirming a change

The server asks the user before it deletes a record. Say no first, then yes, then send the same yes again:

```php title="tests/Feature/ConfirmationTest.php"
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Schema\AiScope;
use Tests\TestCase;

it('asks before it deletes an order', function () {
    /** @var TestCase $this */
    $admin = User::query()->where('role', Role::Admin)->firstOrFail();
    $order = Order::query()->firstOrFail();
    $token = app(AccessTokens::class)->create('admin', $admin, 'Test token', Grant::make(AiScope::Read, AiScope::Delete));
    $client = $this->panel()->mcp($token->plainText);
    $arguments = ['resource' => 'orders', 'key' => $order->number];

    $asked = $client->tool('delete-record', $arguments)->assertJsonPath('result.resultType', 'input_required');
    $client->decline($asked)->assertJsonPath('result.structuredContent.error', 'cancelled');
    expect(Order::query()->whereKey($order->id)->exists())->toBeTrue();

    $asked = $client->tool('delete-record', $arguments);
    $client->accept($asked)->assertJsonPath('result.isError', false);
    expect(Order::query()->whereKey($order->id)->exists())->toBeFalse();
    $client->accept($asked)->assertJsonPath('result.structuredContent.error', 'invalid_confirmation');
});
```

The second yes must fail, because each confirmation works once.

Answer a question with `accept` or `decline`, and pass the response that asked.

Some clients can't ask their user. Set what the client can do with `capabilities`, as in `capabilities([])` for a client that can't ask at all. Then check that the server answers `confirmation_unavailable`.

### Checking errors and long work

The server reports a failure in one of three places:

- If the token is wrong, the answer has the HTTP status of an error.
- If the request is wrong, the answer has an error code in `error.code`.
- If a tool can't do its work, it answers with an error of its own in `result.structuredContent.error`.

To call any other method of the protocol, use `call`. For example, a client that declares the `io.modelcontextprotocol/tasks` extension gets a task when a tool runs in the queue. Follow the task with `call('tasks/get', ['taskId' => $id])`, and stop it with `tasks/cancel`.

## Testing the HTTP API

### Reading and saving

Your panel must serve [the API](../ai-and-api/http-api.md) first. Call it with Laravel's own HTTP tests. Each record comes with a tag, which you send back when you save:

```php title="tests/Feature/ApiTest.php"
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Schema\AiScope;
use Tests\TestCase;

use function Pest\Laravel\withToken;

function scriptOf(User $user, AiScope ...$scopes): string
{
    return app(AccessTokens::class)->create('admin', $user, 'Test token', Grant::make(...$scopes))->plainText;
}

it('corrects the notes of the order that it read', function () {
    /** @var TestCase $this */
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    $order = Order::query()->firstOrFail();
    withToken(scriptOf($staff, AiScope::Read, AiScope::Write));

    $etag = $this->getJson("/admin/api/orders/{$order->number}")->assertOk()->headers->get('ETag');

    $this->withHeader('If-Match', (string) $etag)
        ->patchJson("/admin/api/orders/{$order->number}", ['notes' => 'Leave at the door'])
        ->assertOk();
    expect($order->refresh()->notes)->toBe('Leave at the door');
});
```

### Checking what fails

By default, the API refuses a save without the tag, a save with a wrong value and a save with an old tag. Check that none of them changes the record:

```php title="tests/Feature/ApiTest.php"
it('changes an order by a valid write with the current tag alone', function () {
    /** @var TestCase $this */
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    $order = Order::query()->firstOrFail();
    $url = "/admin/api/orders/{$order->number}";
    $country = $order->shipping_country;
    withToken(scriptOf($staff, AiScope::Read, AiScope::Write));
    $etag = $this->getJson($url)->headers->get('ETag');

    $this->patchJson($url, ['notes' => 'Leave at the door'])->assertStatus(428);

    $this->withHeader('If-Match', (string) $etag);
    $this->patchJson($url, ['shipping_country' => ''])
        ->assertUnprocessable()
        ->assertJsonPath('errors.0.pointer', '/shipping_country');
    $this->patchJson($url, ['notes' => 'Leave at the door'])->assertOk();
    $this->patchJson($url, ['notes' => 'Call first'])
        ->assertStatus(412)
        ->assertJsonPath('record.notes', 'Leave at the door');

    $order->refresh();
    expect($order->notes)->toBe('Leave at the door')
        ->and($order->shipping_country)->toBe($country);
});
```

The API answers these with `428`, `422` and `412`.

### Running an action

A client needs the scope for actions. Try the action without this scope first. Then run it, and compare the records that changed with the ones that you asked for:

```php title="tests/Feature/ApiTest.php"
it('ships every processing order but one', function () {
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    $orders = Order::query()->where('status', OrderStatus::Processing)->orderBy('id')->get();
    $held = $orders->firstOrFail();
    $body = ['selection' => ['all' => true, 'tab' => 'processing', 'except' => [$held->number]]];

    withToken(scriptOf($staff, AiScope::Read))
        ->postJson('/admin/api/orders/actions/mark-selected-as-shipped', $body)
        ->assertForbidden();

    withToken(scriptOf($staff, AiScope::Read, AiScope::Actions))
        ->postJson('/admin/api/orders/actions/mark-selected-as-shipped', $body)
        ->assertOk()
        ->assertJsonCount($orders->count() - 1, 'records')
        ->assertJsonPath('records.0.outcome', 'succeeded');

    expect($held->refresh()->status)->toBe(OrderStatus::Processing)
        ->and(Order::query()->where('status', OrderStatus::Processing)->count())->toBe(1);
});
```

You may also limit a client to some resources or stores with `only` and `onlyTenants` on the grant. Any other record must answer `404`.

If an action runs in the queue, the API answers `202`. Read the progress at the address in the `Location` header.

### Sending other requests

Every other address of the API works the same way. Create a record with `postJson`, delete one with `deleteJson` and list them with `getJson`. You may also use `getJson` to search at `/admin/api/search`, and to read the description of the API at `/admin/api/openapi.json`. To send a header, use `withHeader`.

## Testing the assistant

### Scripting the answers

A fake model answers what you write, so your tests need no key and no network. Install it with `fakeAssistant` before you create the assistant, or the test may call the real model. This test writes two answers, and checks what the model received:

```php title="tests/Feature/AssistantAnswerTest.php"
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Schema\MessageStatus;
use Halogen\Testing\Reply;
use Tests\TestCase;

it('answers from the orders', function () {
    /** @var TestCase $this */
    $this->actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $order = Order::query()->firstOrFail();
    $order->forceFill(['notes' => 'Leave it with the neighbour at 12.'])->save();
    $provider = $this->fakeAssistant(
        Reply::call('list-records', ['resource' => 'orders', 'search' => $order->number]),
        Reply::text("Order {$order->number} waits to ship."),
    );

    $this->panel()->assistant()->send('Which orders wait to ship?')
        ->assertStatus(MessageStatus::Completed)
        ->assertToolCalled('list-records')
        ->assertNothingProposed()
        ->assertText("Order {$order->number} waits to ship.");
    $provider->assertPrompted($order->number)
        ->assertNotPrompted('Leave it with the neighbour');
});
```

The last line matters most. The AI may not read the notes of an order, so the model must never receive them. You may also check which tools it could use with `assertOffered`, and how often it was asked with `assertSteps`.

If the model asks for an answer that you didn't write, the test fails.

A model may also use several tools at once. Script this with `andCall`, as in `Reply::call('get-shared-context')->andCall('list-records', ['resource' => 'orders'])`. If a call needs what the last tool returned, pass a function, which receives that result.

### Approving a change

The assistant asks the user before it changes a record. Check that the record is still the same, then approve the change:

```php title="tests/Feature/AssistantApprovalTest.php"
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Schema\MessageStatus;
use Halogen\Testing\Reply;
use Tests\TestCase;

it('ships an order once the staff member approves', function () {
    /** @var TestCase $this */
    $this->actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $order = Order::query()->where('status', OrderStatus::Processing)->firstOrFail();
    $this->fakeAssistant(
        Reply::call('run-action', ['resource' => 'orders', 'action' => 'mark-as-shipped', 'keys' => [$order->number]]),
        Reply::text("Order {$order->number} is with the carrier."),
    );
    $assistant = $this->panel()->assistant();

    $asked = $assistant->send("Ship order {$order->number}")
        ->assertStatus(MessageStatus::AwaitingApproval)
        ->assertProposed('run-action', [$order->number]);
    expect($order->refresh()->status)->toBe(OrderStatus::Processing);

    $assistant->approve($asked)
        ->assertStatus(MessageStatus::Completed)
        ->assertText("Order {$order->number} is with the carrier.");
    expect($order->refresh()->status)->toBe(OrderStatus::Shipped);
    $assistant->approve($asked)->assertHttpStatus(409);
});
```

The second approval must answer `409`, so the order ships only once.

### Declining a change

If the user says no, the record stays as it is, and the model receives the reason:

```php title="tests/Feature/AssistantDeclineTest.php"
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Schema\MessageStatus;
use Halogen\Testing\Reply;
use Tests\TestCase;

it('leaves an order whose delete was declined', function () {
    /** @var TestCase $this */
    $this->actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $order = Order::query()->firstOrFail();
    $provider = $this->fakeAssistant(
        Reply::call('delete-record', ['resource' => 'orders', 'key' => $order->number]),
        Reply::text("I left order {$order->number} as it is."),
    );
    $assistant = $this->panel()->assistant();

    $asked = $assistant->send("Delete order {$order->number}");
    $assistant->decline($asked, 'The customer paid for it.')
        ->assertStatus(MessageStatus::Completed)
        ->assertText("I left order {$order->number} as it is.");
    expect($order->fresh())->not->toBeNull();
    $provider->assertPrompted('The customer paid for it.');
});
```

### Sharing the open page

A user may share what they look at with the assistant. This test shares an order, and checks that its notes stay private:

```php title="tests/Feature/AssistantSharedPageTest.php"
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Testing\Reply;
use Tests\TestCase;

it('reads the order that the page shares', function () {
    /** @var TestCase $this */
    $this->actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $order = Order::query()->firstOrFail();
    $order->forceFill(['notes' => 'Gift for Ethan, no invoice in the box.'])->save();
    $provider = $this->fakeAssistant(
        Reply::call('get-shared-context'),
        Reply::text('It goes out today.'),
    );

    $this->panel()->assistant()
        ->shareRecord('orders', $order)
        ->send('When does this one ship?')
        ->assertToolCalled('get-shared-context')
        ->assertText('It goes out today.');
    $provider->assertPrompted($order->number)
        ->assertNotPrompted('no invoice in the box');
});
```

You may also share a list, the selected rows or an open form with `shareList`, `shareSelection` and `shareForm`. If the record is under a parent, build what you share yourself and pass it to `share`.

### Testing limits and failures

By default, a user may send ten messages a minute. The first of these tests sends one message more. In the second test, the model fails:

```php title="tests/Feature/AssistantLimitsTest.php"
use App\Enums\Role;
use App\Models\User;
use Halogen\Schema\MessageStatus;
use Halogen\Testing\Reply;
use Tests\TestCase;

it('holds back the eleventh message in a minute', function () {
    /** @var TestCase $this */
    $this->actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $this->fakeAssistant(...array_fill(0, 10, Reply::text('Noted.')));
    $assistant = $this->panel()->assistant();
    foreach (range(1, 10) as $message) {
        $assistant->send("Note {$message}")->assertStatus(MessageStatus::Completed);
    }

    $assistant->request('POST', body: ['text' => 'And this'])->assertTooManyRequests()->assertHeader('Retry-After');
});

it('fails the answer where the provider is down', function () {
    /** @var TestCase $this */
    $this->actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $this->fakeAssistant(Reply::failure(503));

    $this->panel()->assistant()->send('Which orders wait to ship?')->assertStatus(MessageStatus::Failed);
});
```

Some other cases have a helper too:

- To refuse with an HTTP status, pass that status to `Reply::failure`.
- To set the tokens that count for the user's budget, use `usage`.
- To run code while an answer is on its way, such as a `stop`, pass a function to `during`.
- To read an answer that goes on in another page, use `follow`.
- To check the message of a failed answer, use `assertFailed`.
- To read the saved messages, use `show`. To send any other request, use `request`.
- To continue an older conversation, pass its ID to `in`. The ID of the current one is in `conversation`.

You may also read an answer yourself. Its text is in `text`, and the changes that wait for the user are in `waiting`. The stream that brought it is in `chunks`, and the response is in `response`.

### Testing a screen

The assistant may answer with [a screen](../ai-and-api/assistant-screens.md) instead of text. You may test a screen without a model. Pass it to `resolveScreen` with a user, and check that this user may see it with `assertResolved`. If the screen names a value that the user may not read, check the refusal with `assertFault`, which takes the place and the message. What the screen shows is in the `view` of the result.

## Available methods

| Option | Method | Does |
|---|---|---|
| Plugin | `assertPluginConforms` | Check a plugin. |
| Small application | `getPackageProviders` | Test a plugin on its own. |
| Component | `assertCustomProps` | Check the values of a component. |
| Record store | `StoreFixtures`, `assertStoreConforms` | Check a store of records. |
| Look | `assertRendererConforms`, `assertThemeConforms`, `assertIconSetConforms` | Check a renderer, a theme or icons. |
| Fake search | `FakeGlobalSearchProvider`, `result`, `searches`, `assertSearched`, `assertNothingSearched`, `assertGlobalSearchProviderResults` | Stand in for a search of your own. |
| Fake translations | `FakeTranslations`, `translates`, `fallback` | Stand in for the store of translated values. |
| Fake company login | `FakeIdentityProvider`, `publishKeys`, `jwkSet`, `idJag` | Stand in for a company login. |
| Access token | `AccessTokens::create` | Create a token. |
| Rights | `Grant::make`, `only`, `onlyTenants` | Limit what a client may do. |
| MCP client | `mcp`, `tools`, `tool`, `call`, `capabilities` | Send a request to the MCP server. |
| MCP confirmation | `accept`, `decline` | Answer the question of a tool. |

| MCP task | `call` | Follow work in the queue. |
| MCP checks | `assertJsonPath` | Check an answer of the MCP server. |
| API client | `getJson`, `postJson`, `patchJson`, `deleteJson`, `withHeader` | Send a request to the API. |
| API checks | `assertStatus`, `assertJsonPath` | Check an answer of the API. |
| Model | `fakeAssistant`, `script`, `assertPrompted`, `assertNotPrompted`, `assertOffered`, `assertSteps` | Stand in for the AI model. |
| Reply | `Reply::text`, `Reply::call`, `andCall`, `Reply::failure` | Write what the model answers. |
| Slow or counted reply | `during`, `usage` | Hold a reply, or count its tokens. |
| Conversation | `assistant`, `send`, `approve`, `decline`, `stop`, `follow`, `show`, `conversation`, `in`, `request` | Talk to the assistant. |
| Shared page | `shareRecord`, `shareList`, `shareSelection`, `shareForm`, `share` | Share what the user looks at. |
| Answer | `assertStatus`, `assertText`, `assertToolCalled`, `assertToolError`, `assertProposed`, `assertNothingProposed`, `assertFailed`, `assertHttpStatus` | Check an answer of the assistant. |
| Read an answer | `text`, `waiting`, `chunks` | Read an answer of the assistant yourself. |
| Screen | `resolveScreen`, `assertResolved`, `assertFault` | Check a screen that the assistant draws. |
