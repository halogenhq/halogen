<?php

declare(strict_types=1);

// #region test-and-deploy/test-actions/events-and-notifications-1
use App\Admin\Actions\MarkAsShipped;
use App\Admin\CustomerResource;
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Customer;
use App\Models\Order;
use App\Models\User;
use Halogen\Events\ActionRan;
use Halogen\Events\RecordUpdated;
use Illuminate\Support\Facades\Event;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('says who moved a customer and shipped an order', function () {
    /** @var TestCase $this */
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    actingAs($staff);
    $customer = Customer::query()->firstOrFail();
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    Event::fake([RecordUpdated::class, ActionRan::class]);

    $this->panel()->resource(CustomerResource::class)
        ->update($customer, ['name' => $customer->name, 'email' => $customer->email, 'country' => 'Japan'])
        ->assertSaved();
    Event::assertDispatched(fn (RecordUpdated $event): bool => $event->actor === $staff->id
        && $event->record->is($customer)
        && $event->changes['country'] === 'Japan');

    $this->panel()->resource(OrderResource::class)->callAction(MarkAsShipped::class, $order)->assertSaved();
    Event::assertDispatched(fn (ActionRan $event): bool => $event->actor === $staff->id
        && $event->action === 'mark-as-shipped');
});
// #endregion test-and-deploy/test-actions/events-and-notifications-1
