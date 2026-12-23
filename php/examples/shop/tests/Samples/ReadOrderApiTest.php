<?php

declare(strict_types=1);

// #region integrations/http-api/9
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
// #endregion integrations/http-api/9

beforeEach(fn () => servesOrdersToPrograms());
