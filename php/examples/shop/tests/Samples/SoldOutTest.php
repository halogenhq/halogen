<?php

declare(strict_types=1);

// #region panels/notifications/database-13
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use App\Notifications\StockAlerts;
use Illuminate\Support\Facades\Notification;
use Tests\TestCase;

it('tells the admins of a product that sold out', function () {
    /** @var TestCase $this */
    Notification::fake();
    $admin = User::factory()->create(['role' => Role::Admin]);
    $staff = User::factory()->create(['role' => Role::Staff]);
    $product = Product::query()->firstOrFail();

    StockAlerts::soldOut($product);

    $this->assertDatabaseNotificationSent($admin, "{$product->name} sold out");
    $this->assertDatabaseNotificationNotSent($staff);
});
// #endregion panels/notifications/database-13
