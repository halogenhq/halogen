<?php

declare(strict_types=1);

// #region test-and-deploy/test-extensions/mcp-2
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
// #endregion test-and-deploy/test-extensions/mcp-2

beforeEach(fn () => servesOrdersToPrograms());
