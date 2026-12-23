<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region testing/actions-and-accounts/queued-action
use App\Admin\ProductResource;
use App\Enums\ProductStatus;
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use Halogen\Schema\Status;
use Illuminate\Support\Facades\Bus;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('queues the products to archive', function () {
    /** @var TestCase $this */
    Bus::fake();
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $product = Product::query()->where('status', ProductStatus::Active)->firstOrFail();

    $this->panel()->resource(ProductResource::class)
        ->callBulkAction('archive-selected', [$product])
        ->assertNotified(Status::Info, 'Archive is running in the background.');

    $this->assertActionQueued(ProductResource::class, 'archive-selected', jobs: 1);
});

it('archives the products from the queue', function () {
    /** @var TestCase $this */
    actingAs($admin = User::query()->where('role', Role::Admin)->firstOrFail());
    $product = Product::query()->where('status', ProductStatus::Active)->firstOrFail();

    $this->panel()->resource(ProductResource::class)->callBulkAction('archive-selected', [$product]);

    expect($product->refresh()->status)->toBe(ProductStatus::Archived)
        ->and($admin->notifications()->sole()->data)->toHaveKey('title', 'Archive: done for 1.');
});
// #endregion testing/actions-and-accounts/queued-action

beforeEach(fn () => ArchivedProducts::serve());
