<?php

declare(strict_types=1);

use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Category;
use App\Models\Order;
use Docs\Tables\Board;
use Docs\Tables\Calendar;
use Docs\Tables\Editable;
use Docs\Tables\EmptyList;
use Docs\Tables\Reordering;
use Halogen\Table\Table;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\get;

// The samples of the lists that write their records in a layout of their own.

/** @param class-string<Halogen\Resource<*>> $resource */
function servesList(string $resource, Role $role = Role::Admin): void
{
    ServesPanel::serve(ServesPanel::panel()->resources([$resource]));
    ServesPanel::signIn($role);
}

it('lists what the preview of a whole resource shows', function (string $resource, string $url, string $id) {
    /** @var class-string<Halogen\Resource<*>> $resource */
    servesList($resource);
    $table = decoded(get("/admin/{$url}")->assertOk()->inertiaProps('resource.table'));
    /** @var array<string, mixed> $scene */
    $scene = data_get(decoded(json_decode((string) file_get_contents(scene($id)))), 'resource.table');

    expect(array_diff_key($table, ['locales' => true]))->toEqual($scene);
})->with([
    [Board\OrderResource::class, 'orders', 'tables/board/1'],
    [Calendar\ProductResource::class, 'products', 'tables/calendar/1'],
    [Editable\ProductResource::class, 'products', 'tables/editable-cells/1'],
    [EmptyList\ProductResource::class, 'products', 'tables/layout/empty-state-2'],
    [Reordering\CategoryResource::class, 'categories', 'tables/reordering/1'],
]);

it('lets an admin alone reopen a delivered order', function (Role $role, bool $isMoved) {
    /** @var array<string, Table> $samples */
    $samples = require dirname(__DIR__).'/docs/tables/board.php';
    ServesPanel::signIn($role);
    $order = Order::query()->where('status', OrderStatus::Delivered)->firstOrFail();

    $answer = $samples['tables/board/can-move']->board?->answer($order, OrderStatus::Pending->value);

    expect($answer?->allowed())->toBe($isMoved)
        ->and($answer?->message())->toBe($isMoved ? null : 'Only an admin reopens a delivered order.');
})->with([[Role::Admin, true], [Role::Staff, false]]);

it('opens the menu with a top-level category, and says which', function () {
    /** @var TestCase $this */
    servesList(Reordering\HookedCategoryResource::class);
    $child = Category::query()->whereNotNull('parent_id')->firstOrFail();
    $others = Category::query()->whereKeyNot($child)->orderBy('position')->get()->all();
    $list = $this->panel()->resource(Reordering\HookedCategoryResource::class);

    $list->reorder([$child, ...$others])->assertForbidden();
    $list->reorder([...$others, $child])->assertInertiaFlash('toasts.0.title', "{$others[0]->name} opens the store's menu");

    expect((new Reordering\Menu)->categories()->modelKeys())->toBe([...array_map(fn (Category $category): mixed => $category->getKey(), $others), $child->id]);
});
