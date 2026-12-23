<?php

declare(strict_types=1);

use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use App\Enums\Role;
use App\Models\Order;
use Docs\Infolists;
use Docs\Policies\OrderPolicy;
use Halogen\Declarations;
use Halogen\Entries\Infolist;
use Halogen\Http\ActionSchema;
use Halogen\Http\FormChoices;
use Halogen\Http\RecordEntries;
use Halogen\Resource;
use Illuminate\Support\Facades\Gate;

use function Pest\Laravel\actingAs;

// The samples of infolists that show a whole resource.

it('shows what the preview shows', function (Resource $resource, string $id) {
    Gate::policy(Order::class, OrderPolicy::class);
    actingAs(member(Role::Admin))->get('/admin/orders');
    /** @var array{record: array<string, mixed>, infolist?: mixed} $scene */
    $scene = decoded(json_decode((string) file_get_contents(scene($id))));
    $record = (new ($resource->model()))->forceFill(array_filter($scene['record'], is_scalar(...)));
    $infolist = $resource->resolveInfolist();
    expect($infolist)->toBeInstanceOf(Infolist::class);

    /** @var Infolist $infolist */
    expect(decoded(app(RecordEntries::class)->infolist($resource, $infolist, $record)->infolist))->toEqual(data_get($scene, 'resource.infolist', $scene['infolist'] ?? null));
})->with([
    [fn (): Resource => new Infolists\OrderResource, 'infolists/entry-basics/13'],
    [fn (): Resource => new Infolists\Shipping\OrderResource, 'infolists/entry-basics/19'],
    [fn (): Resource => new Infolists\Published\ProductResource, 'infolists/index/2'],
]);

it('declares what the panel can serve', function (Resource $resource) {
    Gate::policy(Order::class, OrderPolicy::class);
    $others = [new OrderResource, new CustomerResource, new ProductResource, new CategoryResource, new OrderItemResource, new TagResource];
    app(Declarations::class)->checkWithSchema([$resource, ...array_values(array_filter($others, fn (Resource $other): bool => $other->model() !== $resource->model()))]);

    expect($resource->model())->toBeString();
})->with([
    fn (): Resource => new Infolists\OrderResource,
    fn (): Resource => new Infolists\Shipping\OrderResource,
    fn (): Resource => new Infolists\Placed\OrderResource,
    fn (): Resource => new Infolists\Published\ProductResource,
]);

it('shows when an order was placed beside the fields that edit it', function () {
    actingAs(member(Role::Admin))->get('/admin/orders');
    $form = (new Infolists\Placed\OrderResource)->resolveForm();
    $shown = decoded($form->toSchema(app(ActionSchema::class)->form(new Infolists\Placed\OrderResource, $form->fields, null), app(FormChoices::class)->grant()));

    expect($shown)->toEqual(data_get(json_decode((string) file_get_contents(scene('infolists/entry-basics/21')), associative: true), 'resource.form'));
});
