<?php

declare(strict_types=1);

use Halogen\Action\UrlAction;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Table\Collation;
use Halogen\Table\ColumnGroup;
use Halogen\Table\FiltersGrid;
use Halogen\Table\FiltersSection;
use Halogen\Table\Nulls;
use Halogen\Table\SelectFilter;
use Halogen\Table\Split;
use Halogen\Table\Stack;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\Fixtures\Workshop\Finish;
use Halogen\Tests\Fixtures\Workshop\MechanicResource;
use Halogen\Tests\Fixtures\Workshop\Repair;
use Halogen\Tests\Fixtures\Workshop\RepairTable;
use Halogen\Tests\Fixtures\Workshop\Stage;
use Halogen\Tests\WorkshopTestCase;
use Halogen\Widgets\ListUrl;
use Illuminate\Support\Facades\Gate;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\post;

uses(WorkshopTestCase::class);

beforeEach(fn () => actingAs(user('editor')));

it('describes a cell, a row and where it leads from the record', function () {
    repairs(fn (Columns $repair): Table => Table::make([
        TextColumn::make($repair->title)->colorUsing(fn (Repair $repair): ?Color => $repair->paid ? Color::Success : null)->iconUsing(fn (Repair $repair): ?Icon => $repair->paid ? Icon::Check : null)
            ->tooltipUsing(fn (Repair $repair): string => "No. {$repair->position}")->descriptionUsing(fn (Repair $repair): ?string => $repair->notes)
            ->urlUsing(fn (Repair $repair): ?string => $repair->notes),
    ])->recordColorUsing(fn (Repair $repair): ?Color => $repair->paid ? Color::Warning : null)->recordUrlUsing(fn (Repair $repair): ?string => $repair->notes));
    $paid = repair(['paid' => true, 'position' => 3, 'notes' => 'https://example.com/a']);
    $plain = repair(['notes' => 'javascript:alert(1)']);

    $props = bench('sort=title');
    /** @var array<int, array<string, mixed>> $rows */
    $rows = array_column((array) data_get($props, 'records.data'), null, 'id');
    expect($rows[$paid->id])->toMatchArray(['$color' => 'warning', '$cells' => ['title' => ['color' => 'success', 'description' => 'https://example.com/a', 'icon' => 'check', 'tooltip' => 'No. 3', 'url' => 'https://example.com/a']]])
        ->and($rows[$plain->id])->toMatchArray(['$cells' => ['title' => ['description' => 'javascript:alert(1)', 'tooltip' => 'No. 0']]])
        ->and($rows[$plain->id])->not->toHaveKey('$color')
        ->and($props['recordUrls'])->toBe([$paid->id => 'https://example.com/a', $plain->id => null])
        ->and($props['recordIconNodes'])->toHaveKey('check');
});

it('leads a cell, a row and an action to a filtered list', function () {
    $list = fn (Repair $repair): ListUrl => ListUrl::to(MechanicResource::class)->filter('name', (string) $repair->title);
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)->urlUsing($list)])
        ->recordUrlUsing($list)
        ->recordActions([UrlAction::make('Mechanics')->urlUsing($list)]));
    $key = repair(['title' => 'Chain'])->id;

    $props = bench();
    $url = 'http://localhost/workshop/mechanics?'.http_build_query(['filter' => ['name' => 'Chain']]);
    expect(data_get($props, 'records.data.0.$cells.title.url'))->toBe($url)
        ->and($props['recordUrls'])->toBe([$key => $url])
        ->and(data_get($props, "recordActions.{$key}.mechanics.url"))->toBe($url);
});

it('shows a column that a widget names and the list hides', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title), TextColumn::make($repair->notes)->toggleableHiddenByDefault()]));
    $headers = ['X-Inertia' => 'true', 'X-Inertia-Version' => version('workshop'), 'X-Inertia-Partial-Component' => 'Halogen/Dashboard', 'X-Inertia-Partial-Data' => 'widget:repair-table'];
    $shown = fn (): array => array_map(
        fn (mixed $column): array => [data_get($column, 'name'), data_get($column, 'toggleable'), data_get($column, 'toggledHiddenByDefault')],
        (array) data_get(get('/workshop/overview', $headers)->assertOk()->json('props'), 'widget:repair-table.resource.table.columns'),
    );

    expect($shown())->toBe([['title', false, null], ['notes', true, true]]);
    RepairTable::$named = ['notes', 'title'];
    expect($shown())->toBe([['notes', true, null], ['title', false, null]]);
});

it('leads the row of a widget to the modal that a simple resource opens, or else to its page', function (bool $isEdited, string $to) {
    MechanicResource::$isInModals = true;
    MechanicResource::$isEdited = $isEdited;
    Gate::before(fn (User $user, string $ability): ?bool => $ability === 'update' ? true : null);
    $key = mechanic('Ada')->id;
    $headers = ['X-Inertia' => 'true', 'X-Inertia-Version' => version('workshop'), 'X-Inertia-Partial-Component' => 'Halogen/Dashboard', 'X-Inertia-Partial-Data' => 'widget:mechanic-table'];

    expect(data_get(get('/workshop/overview', $headers)->assertOk()->json('props'), "widget:mechanic-table.recordUrls.{$key}"))->toBe("http://localhost/workshop/mechanics{$to}{$key}");
})->with([[true, '?edit='], [false, '/']]);

it('sanitizes the HTML of a cell', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title), TextColumn::make($repair->notes)->html()]));
    repair(['notes' => '<p onclick="x()">Hot <script>alert(1)</script><strong>water</strong></p>']);

    expect(data_get(bench(), 'records.data.0.notes'))->toBe('<p>Hot <strong>water</strong></p>');
});

it('leaves a column that the user may not see out of a layout and a group', function () {
    repairs(fn (Columns $repair): Table => Table::make([Split::make([TextColumn::make($repair->title), Stack::make([TextColumn::make($repair->code)->visibleFor('seeCode')])])]));
    expect((string) json_encode(data_get(bench(), 'resource.table')))->not->toMatch('/code|stack/');

    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title), ColumnGroup::make('Inside', [TextColumn::make($repair->code)->visibleFor('seeCode')])]));
    expect(wire(data_get(bench(), 'resource.table')))->not->toHaveKey('columnGroups');
});

it('shows as many cards and filters side by side as fit', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->contentGrid(2)
        ->filters([SelectFilter::make($repair->stage)->options(['waiting' => 'Waiting']), TernaryFilter::make($repair->paid)])
        ->filtersFormColumns(3)
        ->filtersFormSchema([FiltersGrid::make(['stage'])->columns(2), FiltersSection::make('Money', ['paid'])->columns(2)]));
    $table = wire(data_get(bench(), 'resource.table'));
    $two = ['default' => 1, 'md' => 2];

    expect($table)->toMatchArray(['contentGrid' => $two, 'columnsLayout' => [['type' => 'column', 'name' => 'title']], 'filtersFormColumns' => [...$two, '2xl' => 3]])
        ->and(data_get($table, 'filtersFormSchema.*.columns'))->toBe([$two, $two]);
});

it('opens a row on what the reader may see of its record', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])
        ->expand(Infolist::make([TextEntry::make($repair->notes), TextEntry::make($repair->code)->visibleFor('seeCode')])));
    $repair = repair(['notes' => 'Leaks', 'code' => 'K-9']);

    getJson("/workshop/repairs/{$repair->id}/expansion")->assertOk()->assertHeader('Cache-Control', 'no-store, private')->assertExactJson(['urls' => [], 'values' => ['notes' => 'Leaks']]);
    getJson('/workshop/repairs/999/expansion')->assertNotFound();
    expect(data_get(bench(), 'resource.table.expansion.components.*.name'))->toBe(['notes']);
});

it('has no expansion that the table does not declare', function () {
    getJson('/workshop/repairs/'.repair()->id.'/expansion')->assertNotFound();
});

it('offers and runs no action of a table that is read-only for the user', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)->action(Finish::class)])->recordActions([Finish::class])->readOnlyFor('lookOnly'));
    $repair = repair();

    expect(data_get(bench(), 'resource.table.columns.0.action'))->toBe('finish')->and(data_get(bench(), 'resource.table.readOnly'))->toBeNull();
    post("/workshop/repairs/{$repair->id}/actions/finish")->assertRedirect();
    expect($repair->refresh()->stage)->toBe(Stage::Done);

    switchTo(user('writer', 'grace@example.com'));
    expect(data_get(bench(), 'resource.table'))->toMatchArray(['readOnly' => true, 'recordActions' => []])
        ->and(wire(data_get(bench(), 'resource.table.columns.0')))->not->toHaveKey('action');
    post("/workshop/repairs/{$repair->id}/actions/finish")->assertForbidden();
});

it('reads the records after the page where the table is slow', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->lazyLoaded());
    repair();

    $page = wire(pageOf(get('/workshop/repairs')->assertOk()));
    expect($page['props'])->not->toHaveKey('records')->and((array) data_get($page, 'deferredProps.default'))->toContain('records', 'can', 'recordActions');
});

it('shows every record on one page, as many as the user may select at most', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->withoutPagination()->maxSelectableRecords(3));
    foreach (range(1, 4) as $at) {
        repair(['title' => "Kettle {$at}"]);
    }

    expect(data_get(bench('per_page=1'), 'records.data'))->toHaveCount(3)->and(data_get(bench(), 'resource.table.withoutPagination'))->toBeTrue();
});

it('offers a page of every record that the user may select', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->paginated([1, 500])->allPaginationPageOption()->maxSelectableRecords(3));
    foreach (range(1, 4) as $at) {
        repair(['title' => "Kettle {$at}"]);
    }

    expect(data_get(bench(), 'resource.table.paginationPageOptions'))->toBe([1, 3])
        ->and(data_get(bench('per_page=3'), 'records.data'))->toHaveCount(3)
        ->and(data_get(bench('per_page=500'), 'records.data'))->toHaveCount(1);
});

it('sorts and searches a column as its codes are written', function () {
    repairs(fn (Columns $repair): Table => Table::make([
        TextColumn::make($repair->title)->searchable()->withoutSearchFolding()->sortable()->sortCollation(Collation::Binary),
        TextColumn::make($repair->notes)->sortable()->sortNulls(Nulls::First),
    ]));
    foreach ([['b', 'x'], ['B', null], ['a', 'y'], ['A', null]] as [$title, $notes]) {
        repair(['title' => $title, 'notes' => $notes]);
    }
    $titles = fn (string $query): mixed => data_get(bench($query), 'records.data.*.title');

    expect($titles('sort=title'))->toBe(['A', 'B', 'a', 'b'])
        ->and($titles('sort=-title'))->toBe(['b', 'a', 'B', 'A'])
        ->and($titles('sort=notes,title'))->toBe(['A', 'B', 'b', 'a'])
        ->and($titles('sort=-notes,title'))->toBe(['A', 'B', 'a', 'b'])
        ->and($titles('search=B'))->toBe(['B']);
});

it('orders its default sort as a column that the user can\'t sort by says', function () {
    repairs(fn (Columns $repair): Table => Table::make([
        TextColumn::make($repair->title),
        TextColumn::make($repair->notes)->sortNulls(Nulls::First),
    ])->defaultSort($repair->notes, SortDirection::Descending));
    foreach (['x' => 'a', 'y' => null, 'z' => 'b'] as $title => $notes) {
        repair(['title' => $title, 'notes' => $notes]);
    }

    expect(data_get(bench(), 'records.data.*.title'))->toBe(['y', 'z', 'x']);
});

it('loads the options of a filter for its user after the records', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->filters([SelectFilter::make($repair->notes)->optionsUsing(fn (User $user): array => ['K-1' => "{$user->name}'s kettles"])]));
    repair(['title' => 'Kettle', 'notes' => 'K-1']);
    repair(['title' => 'Lamp', 'notes' => 'L-1']);
    $props = bench();

    expect(data_get($props, 'resource.table.filters.0'))->toMatchArray(['name' => 'notes'])->and(data_get($props, 'resource.table.filters.0'))->not->toHaveKey('options')
        ->and(data_get($props, 'filters.0.options'))->toBe(['K-1' => "Ada Lovelace's kettles"])
        ->and(data_get(bench('filter[notes]=L-1'), 'records.data.*.title'))->toBe(['Lamp'])
        ->and(tableProblems(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->filters([SelectFilter::make($repair->notes)->options(['a' => 'A'])->optionsUsing(fn (): array => [])])))->toHaveCount(1);
});
