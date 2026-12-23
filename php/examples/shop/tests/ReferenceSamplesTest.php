<?php

declare(strict_types=1);

use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Customer;
use App\Models\Order;
use Docs\Integrations;
use Docs\Reference;
use Docs\Reference\PendingOrders;
use Docs\Reference\Snippets;
use Halogen\Mcp\Mcp;
use Halogen\RedirectPage;
use Halogen\Schema\AiScope;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\withToken;

it('sets the panel as the methods say', function () {
    $saving = Snippets::saving();
    $files = Snippets::files();
    ServesPanel::serve($files);

    expect($saving->definition()->createPageRedirect)->toBe(RedirectPage::Index)
        ->and($saving->definition()->editPageRedirect)->toBe(RedirectPage::Index)
        ->and($files->definition()->exportsRetention)->toBe(2);
});

it('lists and edits the orders', function () {
    /** @var TestCase $this */
    serveWithShop(Reference\OrderResource::class);
    ServesPanel::signIn(Role::Staff);
    $order = Order::query()->firstOrFail();
    $customer = Customer::query()->whereKeyNot($order->customer_id)->firstOrFail();
    $orders = $this->panel()->resource(Reference\OrderResource::class);

    $orders->index()->assertCanSeeTableRecords($order);
    $orders->update($order, ['number' => $order->number, 'customer_id' => $customer->id])->assertSaved();
    expect($order->refresh()->customer_id)->toBe($customer->id);
});

it('opens the orders to clients without their notes', function () {
    /** @var TestCase $this */
    servesPrograms(Integrations\Snippets::api()->mcp(Mcp::make()), Reference\Clients\OrderResource::class);
    $order = Order::query()->firstOrFail();
    $order->forceFill(['notes' => 'Ring twice'])->save();

    $this->panel()->mcp(granted(Role::Admin))->tool('get-record', ['resource' => 'orders', 'key' => $order->number])
        ->assertJsonPath('result.isError', false)
        ->assertDontSee('Ring twice');
    withToken(granted(Role::Admin, AiScope::Read))->getJson("/admin/api/orders/{$order->number}")->assertOk()->assertDontSee('Ring twice');
});

it('reads the pending orders that a user may see', function () {
    expect(app(PendingOrders::class)->for(member(Role::Staff)))
        ->toHaveCount(Order::query()->where('status', OrderStatus::Pending)->count());
});
