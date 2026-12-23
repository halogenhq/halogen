<?php

declare(strict_types=1);

use App\Enums\ProductStatus;
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use Docs\Queued\ArchiveSelected;
use Docs\Queued\ProductResource;
use Halogen\Schema\Status;
use Illuminate\Support\Facades\Bus;
use Illuminate\Support\Facades\Notification;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

beforeEach(function () {
    ServesPanel::serve(ServesPanel::panel()->databaseNotifications()->resources([ProductResource::class]));
});

// #region testing/actions-and-accounts/queued-action
it('puts the archive on the queue', function () {
    /** @var TestCase $this */
    Bus::fake();
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());

    $this->panel()->resource(ProductResource::class)
        ->callBulkAction(ArchiveSelected::class, [Product::query()->firstOrFail()])
        ->assertNotified(Status::Info, 'Archive is running in the background.');

    $this->assertActionQueued(ProductResource::class, ArchiveSelected::class, jobs: 1);
});

it('archives the products and tells the admin', function () {
    /** @var TestCase $this */
    Notification::fake();
    $admin = User::query()->where('role', Role::Admin)->firstOrFail();
    actingAs($admin);
    $product = Product::query()->where('status', ProductStatus::Active)->firstOrFail();

    $this->panel()->resource(ProductResource::class)->callBulkAction(ArchiveSelected::class, [$product]);

    expect($product->refresh()->status)->toBe(ProductStatus::Archived);
    $this->assertDatabaseNotificationSent($admin, 'Archive: done for 1.');
});
// #endregion testing/actions-and-accounts/queued-action
