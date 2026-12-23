<?php

declare(strict_types=1);

use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use App\Enums\ProductStatus;
use App\Enums\Role;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use App\Models\Tag;
use Docs\Hooks;
use Docs\Nested;
use Docs\Pages\Confirmed;
use Docs\Pages\Redirect;
use Docs\Realtime\Polling;
use Halogen\Action\DeleteAction;
use Halogen\Resource;
use Halogen\Schema\Status;
use Tests\ServesPanel;
use Tests\TestCase;

// The samples that write a record in their own way, lead on from it and tell of it.

beforeEach(fn () => ServesPanel::signIn(Role::Admin));

/** @param class-string<Resource<*>> ...$resources */
function servesEach(string ...$resources): void
{
    ServesPanel::serve(ServesPanel::panel()->resources(array_values($resources)));
}

it('renames the slug of a tag with its name', function () {
    /** @var TestCase $this */
    servesEach(Hooks\TagResource::class);
    $tag = Tag::query()->forceCreate(['name' => 'Sale', 'slug' => 'sale']);

    $this->panel()->resource(Hooks\TagResource::class)->update($tag, ['name' => 'Back in Stock'])->assertSaved();
    expect($tag->refresh()->slug)->toBe('back-in-stock');
});

it('erases a customer and keeps the row', function (string $resource) {
    /** @var TestCase $this */
    /** @var class-string<resource<Customer>> $resource */
    servesEach($resource);
    $customer = Customer::query()->has('orders')->firstOrFail();
    $orders = $customer->orders()->count();

    $this->panel()->resource($resource)->callAction(DeleteAction::class, $customer)->assertSaved();
    expect($customer->refresh()->only('name', 'email', 'phone'))->toBe(['name' => 'Erased customer', 'email' => "erased-{$customer->id}@shop.invalid", 'phone' => null])
        ->and($customer->orders()->count())->toBe($orders);
})->with([Hooks\Erased\CustomerResource::class, Hooks\OneAction\CustomerResource::class]);

it('lists the items on the page of their order', function () {
    /** @var TestCase $this */
    $order = Order::query()->has('items')->firstOrFail();
    $items = $order->items()->get()->all();
    foreach ([Nested\Manager\OrderResource::class, Nested\Options\OrderResource::class] as $orders) {
        servesEach($orders, Nested\OrderItemResource::class, CustomerResource::class, ProductResource::class, CategoryResource::class, TagResource::class);
        $page = $this->panel()->resource($orders);
        $page->relationManager(Nested\OrderItemResource::class, $order)->viewTable()->assertCanSeeTableRecords(...$items);
        expect(data_get($page->show($order)->prop('relationManagers'), '*.label'))->toBe(['Items'])
            ->and(data_get($page->edit($order)->prop('relationManagers'), '*.label'))->toBe($orders === Nested\Options\OrderResource::class ? [] : ['Items']);
    }
});

it('leads where the resource or the panel says', function () {
    /** @var TestCase $this */
    servesEach(Redirect\CustomerResource::class);
    $customer = Customer::query()->firstOrFail();
    $input = ['name' => $customer->name, 'email' => $customer->email, 'country' => 'France'];
    $this->panel()->resource(Redirect\CustomerResource::class)->update($customer, $input)->assertRedirect('/admin/customers');

    ServesPanel::serve((new Redirect\AdminPanelProvider(app()))->panel()->resources([Confirmed\CustomerResource::class]));
    $customers = $this->panel()->resource(Confirmed\CustomerResource::class);
    $customers->update($customer, $input)->assertRedirect('/admin/customers');
    $customers->store(['name' => 'Ethan Carter', 'email' => 'ethan@shop.test', 'country' => 'France'])
        ->assertRedirect('/admin/customers/'.Customer::query()->latest('id')->firstOrFail()->id)
        ->assertNotified(Status::Success, 'Customer created');
});

it('says what the previews show', function () {
    /** @var TestCase $this */
    $toast = fn (string $id): mixed => data_get(decoded(json_decode((string) file_get_contents(scene($id)))), 'toasts.0');
    expect(Confirmed\CustomerResource::welcome('Ethan Carter')->toArray())->toEqual($toast('resources/creating-records/welcome'))
        ->and(Confirmed\ProductResource::saved('Pulse Sport Earbuds', true)->toArray())->toEqual($toast('resources/editing-records/message'));

    servesEach(Confirmed\ProductResource::class);
    $product = Product::query()->where('status', ProductStatus::Draft)->firstOrFail();
    $this->panel()->resource(Confirmed\ProductResource::class)->update($product, ['name' => 'Kettle'])->assertNotified(Status::Success, 'Product saved');
    expect(session('inertia.flash_data.toasts.0.body'))->toBe('Kettle');
});

it('polls the list as the preview shows it', function () {
    /** @var TestCase $this */
    servesEach(Polling\ProductResource::class);
    /** @var array{resource: array{table: array<string, mixed>}} $scene */
    $scene = decoded(json_decode((string) file_get_contents(scene('panels/realtime/live-data-5'))));
    $table = $scene['resource']['table'];

    expect(decoded($this->panel()->resource(Polling\ProductResource::class)->index()->prop('resource.table')))
        ->toMatchArray(array_intersect_key($table, array_flip(['columns', 'recordActions', 'toolbarActions', 'paginationPageOptions', 'pollingInterval', 'pollingToggle'])))
        ->and($table)->toHaveKeys(['pollingInterval', 'pollingToggle']);
});
