<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region resources/activity-log/9
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\ActivityLog\ActivityLogEntry;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('keeps a new country in the order\'s history', function () {
    /** @var TestCase $this */
    actingAs($staff = User::query()->where('role', Role::Staff)->firstOrFail());
    $order = Order::query()->firstOrFail();

    $this->panel()->resource(OrderResource::class)->update($order, ['shipping_country' => 'Canada'])->assertRedirect();

    $this->assertActivityLogged('updated', $order, by: $staff);
    expect(ActivityLogEntry::query()->latest('id')->firstOrFail()->changed('shipping_country'))->toBeTrue();
});
// #endregion resources/activity-log/9

beforeEach(fn () => History::serve());
