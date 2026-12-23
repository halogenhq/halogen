<?php

declare(strict_types=1);

// #region test-and-deploy/test-extensions/mcp-1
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
// #endregion test-and-deploy/test-extensions/mcp-1

beforeEach(fn () => servesOrdersToPrograms());
