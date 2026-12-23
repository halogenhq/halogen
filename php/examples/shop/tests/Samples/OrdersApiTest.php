<?php

declare(strict_types=1);

// #region test-and-deploy/test-extensions/http-api-1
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
// #endregion test-and-deploy/test-extensions/http-api-1

// #region test-and-deploy/test-extensions/http-api-2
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
// #endregion test-and-deploy/test-extensions/http-api-2

// #region test-and-deploy/test-extensions/http-api-3
it('ships every processing order but one', function () {
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    $orders = Order::query()->where('status', OrderStatus::Processing)->orderBy('id')->get();
    $held = $orders->firstOrFail();
    $body = ['selection' => ['all' => true, 'read' => 'processing', 'except' => [$held->number]]];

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
// #endregion test-and-deploy/test-extensions/http-api-3

beforeEach(fn () => servesOrdersToPrograms());
