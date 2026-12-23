<?php

declare(strict_types=1);

// #region panels/notifications/broadcast-6
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use App\Notifications\StockAlerts;
use Halogen\Events\NotificationBroadcast;
use Illuminate\Support\Facades\Event;
use Tests\TestCase;

it('shows the admins at once that a product sold out', function () {
    /** @var TestCase $this */
    Event::fake([NotificationBroadcast::class]);
    $admin = User::factory()->create(['role' => Role::Admin]);
    $product = Product::query()->firstOrFail();

    StockAlerts::announceSoldOut($product);

    $this->assertNotificationBroadcast($admin, "{$product->name} sold out");
});
// #endregion panels/notifications/broadcast-6
