<?php

declare(strict_types=1);

use App\Admin;
use App\Enums\Role;
use App\Listeners\ReportLargeRead;
use App\Models\Coupon;
use App\Models\Order;
use App\Models\Product;
use App\Models\Redemption;
use App\Models\Store;
use App\Models\Supplier;
use App\Models\Tag;
use Docs\Integrations\CategoryResource;
use Docs\Integrations\Coupons;
use Docs\Integrations\CreateWarehouseToken;
use Docs\Integrations\CustomerResource;
use Docs\Integrations\Feed;
use Docs\Integrations\IntegrationsPanelProvider;
use Docs\Integrations\Linked;
use Docs\Integrations\Opened;
use Docs\Integrations\OrderResource;
use Docs\Integrations\ProfilePage;
use Docs\Integrations\Restocked;
use Docs\Integrations\Snippets;
use Docs\Integrations\UserPolicy;
use Docs\Modals\Destructive;
use Docs\Policies;
use Docs\Policies\StorePolicy;
use Docs\Relations\SupplierResource;
use Docs\Results\Data\BookPickup;
use Docs\Tenancy;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Events\AiToolCalled;
use Halogen\Events\AiToolOutcome;
use Halogen\Events\Origin;
use Halogen\Panel;
use Halogen\Schema\ActivityOriginKind;
use Halogen\Schema\AiScope;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Console\Kernel;
use Illuminate\Log\Events\MessageLogged;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Log;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\get;
use function Pest\Laravel\withHeaders;
use function Pest\Laravel\withToken;

// The samples of docs/ai-and-api, and those of other pages that a program reads.

it('boots', function (Panel $panel) {
    Gate::policy(Order::class, Policies\OrderPolicy::class);
    ServesPanel::serve($panel);

    expect($panel->definition()->id)->toBe('admin');
})->with([
    fn (): Panel => Snippets::api(),
    fn (): Panel => Snippets::apiSettings(Snippets::api()),
    fn (): Panel => Snippets::mcp(),
    fn (): Panel => Snippets::mcpLimits(Snippets::mcp()),
    fn (): Panel => Snippets::mcpInstructions(Snippets::mcp()),
    fn (): Panel => Snippets::mcpWithoutScreens(Snippets::mcp()),
    fn (): Panel => Snippets::mcpOrigins(Snippets::mcp()),
    fn (): Panel => Snippets::tokens(),
    fn (): Panel => Snippets::oauth(),
    fn (): Panel => Snippets::registration(Snippets::oauth()),
    fn (): Panel => Snippets::identityProvider(Snippets::oauth()),
    fn (): Panel => Snippets::panelAction(Snippets::tokens()),
    fn (): Panel => Snippets::mcp()->resources([CategoryResource::class, CustomerResource::class, Restocked\ProductResource::class]),
    fn (): Panel => Snippets::panelAction(Snippets::tokens())->resources([Linked\ProductResource::class, Admin\TagResource::class]),
]);

it('keeps who took an order from scripts, whoever sends them', function () {
    /** @var TestCase $this */
    servesPrograms(Snippets::api(), OrderResource::class);
    $order = Order::query()->firstOrFail();
    $url = "/admin/api/orders/{$order->number}";
    withToken(granted(Role::Admin, ...AiScope::cases()));

    $read = $this->getJson($url)->assertOk()->assertJsonMissingPath('user_id');
    $this->getJson('/admin/api/orders?sort=user_id')->assertUnprocessable();
    $this->patchJson($url, ['user_id' => null], ['If-Match' => $read->headers->get('ETag')])->assertUnprocessable();
    $this->deleteJson($url)->assertNotFound();
});

it('gives a marketplace its feed, and lets it set the price alone', function () {
    /** @var TestCase $this */
    ServesPanel::serve(Snippets::api()->resources([Feed\ProductResource::class]));
    $product = Product::query()->where('stock', '>', 0)->firstOrFail();
    $url = "/admin/api/products/{$product->slug}";
    withToken(granted(Role::Admin, AiScope::Write));

    $read = $this->getJson($url)->assertOk()->assertExactJson(['sku' => $product->sku, 'name' => $product->name, 'price' => $product->price, 'inStock' => true]);
    withHeaders(['If-Match' => $read->headers->get('ETag')]);
    $this->patchJson($url, ['name' => 'Free', 'price' => '0.00'])->assertClientError();
    $this->patchJson($url, ['price' => '19.99'])->assertOk()->assertJsonPath('price', '19.99');

    expect($product->refresh()->only('name', 'price'))->toBe(['name' => $product->name, 'price' => '19.99']);
});

it('links the tags of a product', function () {
    /** @var TestCase $this */
    ServesPanel::serve(Snippets::api()->resources([Linked\ProductResource::class, Admin\TagResource::class]));
    $product = Product::query()->firstOrFail();
    $tag = Tag::query()->forceCreate(['name' => 'Oak', 'slug' => 'oak']);

    withToken(granted(Role::Admin, AiScope::Write));
    $url = "/admin/api/products/{$product->slug}/relationships/tags";

    $this->postJson($url, ['keys' => [(string) $tag->id]])->assertSuccessful();
    expect($product->tags()->whereKey($tag->id)->exists())->toBeTrue();
    $this->deleteJson($url, ['keys' => [(string) $tag->id]])->assertSuccessful();
    expect($product->tags()->whereKey($tag->id)->exists())->toBeFalse();
});

it('counts the units of a delivery by the carton', function () {
    /** @var TestCase $this */
    ServesPanel::serve(Snippets::mcp()->resources([Restocked\ProductResource::class]));
    $product = Product::query()->firstOrFail();
    $client = $this->panel()->mcp(granted(Role::Admin, AiScope::Actions));

    $client->tool('run-action', ['resource' => 'products', 'action' => 'restock', 'keys' => [$product->slug], 'input' => ['cartons' => 2]])
        ->assertJsonPath('result.isError', false);

    expect($product->refresh()->stock)->toBe($product->getOriginal('stock'))->toBeGreaterThanOrEqual(24);
});

it('lets AI add and edit a category, and keeps the customers from it', function () {
    /** @var TestCase $this */
    ServesPanel::serve(Snippets::mcp()->resources([CategoryResource::class, CustomerResource::class]));
    $client = $this->panel()->mcp(granted(Role::Admin, ...AiScope::cases()));

    $tools = $client->tools();
    expect($tools)->toContain('create-record', 'update-record')->and(in_array('delete-record', $tools, true))->toBeFalse();
    $client->tool('list-records', ['resource' => 'customers'])->assertJsonPath('result.structuredContent.error', 'not_found');
});

it('opens every resource but the closed ones', function () {
    /** @var TestCase $this */
    ServesPanel::serve(Snippets::openPanel(Snippets::mcp())->resources([CustomerResource::class, Admin\CategoryResource::class]));
    $client = $this->panel()->mcp(granted(Role::Admin, AiScope::Read));

    $client->tool('list-records', ['resource' => 'categories'])->assertJsonPath('result.isError', false);
    $client->tool('list-records', ['resource' => 'customers'])->assertJsonPath('result.structuredContent.error', 'not_found');
});

it("opens a plugin's resource alone", function () {
    /** @var TestCase $this */
    Gate::policy(Supplier::class, StorePolicy::class);
    app()->instance(SupplierResource::class, new SupplierResource([]));
    ServesPanel::serve(Snippets::openPlugin(Snippets::mcp())->resources([SupplierResource::class, Admin\CategoryResource::class]));
    $client = $this->panel()->mcp(granted(Role::Admin, AiScope::Read));

    $client->tool('list-records', ['resource' => 'suppliers'])->assertJsonPath('result.isError', false);
    $client->tool('list-records', ['resource' => 'categories'])->assertJsonPath('result.structuredContent.error', 'not_found');
});

it('keeps the notes of an order from AI', function () {
    /** @var TestCase $this */
    servesPrograms(Snippets::mcp(), Opened\OrderResource::class);
    $order = Order::query()->firstOrFail();
    $order->forceFill(['notes' => 'Ring twice'])->save();

    $this->panel()->mcp(granted(Role::Admin))->tool('get-record', ['resource' => 'orders', 'key' => $order->number])
        ->assertJsonPath('result.isError', false)
        ->assertDontSee('Ring twice');
});

it('serves the panel of the scripts, and no page', function () {
    ServesPanel::serve(IntegrationsPanelProvider::class);
    $token = app(AccessTokens::class)->create('integrations', member(Role::Staff), 'A script', Grant::make(AiScope::Read))->plainText;

    withToken($token)->getJson('/integrations/api/orders')->assertOk();
    get('/integrations/login')->assertNotFound();
});

it('keeps the coupons of a store, and the redemptions of them', function () {
    foreach ([Coupon::class, Redemption::class] as $model) {
        Gate::policy($model, StorePolicy::class);
    }
    Gate::before(fn (Authenticatable $user): bool => true);
    /** @var TestCase $this */
    config()->set('auth.providers.users.model', Tenancy\User::class);
    ServesPanel::serve(Snippets::api()->tenant(Store::class)->resources([Coupons\CouponResource::class, Coupons\RedemptionResource::class]));
    [$home, $audio] = array_map(fn (string $slug): Store => Store::query()->forceCreate(['name' => $slug, 'slug' => $slug]), ['home', 'audio']);
    $theirs = Coupon::query()->forceCreate(['store_id' => $audio->id, 'code' => 'AUDIO10', 'percent_off' => 10]);
    $member = Tenancy\User::query()->findOrFail(member(Role::Staff)->id);
    $member->stores()->attach($home);
    $grant = Snippets::readOrdersOf($home);
    withToken(app(AccessTokens::class)->create('admin', $member, 'A script', Grant::make(AiScope::Read, AiScope::Write))->plainText);

    $this->postJson('/admin/home/api/coupons', ['code' => 'HOME10', 'percent_off' => 95])->assertUnprocessable();
    $this->postJson('/admin/home/api/coupons', ['code' => 'HOME10', 'percent_off' => 10])->assertCreated()->assertExactJson(['code' => 'HOME10', 'percentOff' => 10]);
    $ours = Coupon::query()->where('store_id', $home->id)->firstOrFail();
    $this->postJson('/admin/home/api/redemptions', ['coupon_id' => $theirs->id, 'customer_email' => 'ana@example.com'])->assertUnprocessable();
    $this->postJson('/admin/home/api/redemptions', ['coupon_id' => $ours->id, 'customer_email' => 'ana@example.com'])->assertCreated();
    $this->getJson('/admin/audio/api/coupons')->assertNotFound();
    expect($grant->tenants)->toBe([(string) $home->id]);
});

it('makes the tokens of the page, and ends them', function () {
    /** @var TestCase $this */
    servesPrograms(Snippets::tokens(), OrderResource::class);
    $staff = member(Role::Staff);
    app(Kernel::class)->registerCommand(app(CreateWarehouseToken::class));
    Artisan::call('shop:warehouse-token', ['email' => $staff->email]);
    $client = $this->panel()->mcp(trim(Artisan::output()));
    $client->tool('list-records', ['resource' => 'orders'])->assertJsonPath('result.isError', false);
    $client->tool('list-records', ['resource' => 'products'])->assertForbidden();

    Snippets::revokeTokens(app(AccessTokens::class), $staff);
    $client->call('tools/list')->assertUnauthorized();
    expect(Snippets::readOrders()->abilities())->toBe(['read:orders', 'read:products'])
        ->and(Snippets::mixedScopes()->abilities())->toBe(['read', 'write:orders']);
});

it('draws the section of the profile', function () {
    ServesPanel::serve(Snippets::tokens()->profile(ProfilePage::class));
    ServesPanel::signIn(Role::Staff);

    expect(decoded(get('/admin/profile')->assertOk()->inertiaProps('page.form')))->toEqual(formSceneOf('integrations/access/4'));
});

/** @return array<array-key, mixed> */
function formSceneOf(string $id): array
{
    $scene = decoded(json_decode((string) file_get_contents(scene($id))));

    return $scene['form'];
}

it('lets an admin alone end the tokens of others', function () {
    [$admin, $staff] = [member(Role::Admin), member(Role::Staff)];
    foreach ([new UserPolicy, new Policies\RevokesAiAccess] as $policy) {
        expect($policy->revokeAiAccess($admin, $staff))->toBeTrue()->and($policy->revokeAiAccess($staff, $admin))->toBeFalse();
    }
});

it('answers a program with the reference of a pickup, and cancels an order', function () {
    $order = Order::query()->firstOrFail();

    expect((new BookPickup)->handle($order)->data)->toBe(['reference' => "PU-{$order->number}"]);
    (new Destructive\CancelOrder)->handle($order);
    expect($order->refresh()->status->value)->toBe('cancelled');
});

it('tells the team of an app that reached many orders at once', function () {
    $logged = [];
    Log::listen(function (MessageLogged $message) use (&$logged): void {
        $logged[] = [$message->level, $message->message, $message->context];
    });
    $read = fn (int $records): AiToolCalled => new AiToolCalled('admin', 1, new Origin(ActivityOriginKind::Mcp, 'Claude', '7'), null, 'list-records', 'orders', $records, AiToolOutcome::Answered);

    (new ReportLargeRead)->handle($read(20));
    (new ReportLargeRead)->handle($read(50));

    expect($logged)->toBe([['warning', 'An AI app reached many orders.', ['app' => 'Claude', 'user' => 1, 'records' => 50]]]);
});
