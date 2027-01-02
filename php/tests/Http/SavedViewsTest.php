<?php

declare(strict_types=1);

use Halogen\Doctor\Checkup;
use Halogen\Eloquent\Columns;
use Halogen\SavedViews\SavedView;
use Halogen\Schema\Map;
use Halogen\Schema\Status;
use Halogen\Schema\TableDensity;
use Halogen\Schema\TableLayout;
use Halogen\Table\Board;
use Halogen\Table\Group;
use Halogen\Table\SelectFilter;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\Fixtures\Workshop\RepairResource;
use Halogen\Tests\MigratedTables;
use Halogen\Tests\WorkshopTestCase;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Schema;
use PHPUnit\Framework\AssertionFailedError;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\deleteJson;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

uses(WorkshopTestCase::class);

/**
 * The views that the list offers, by name, with a query so that it opens on none.
 *
 * @return array<string, array{id: string, isDefault: bool, isOwn: bool, shared: bool, state: array{layout: mixed, query: string}}>
 */
function viewsOf(): array
{
    /** @var list<array{id: string, name: string, isDefault: bool, isOwn: bool, shared: bool, state: array{layout: mixed, query: string}}> $views */
    $views = data_get(bench('page=1'), 'savedViews.views');

    return array_column($views, null, 'name');
}

/** What a view keeps of the query. */
function keptOf(string $query): string
{
    postJson('/workshop/repairs/saved-views', ['name' => 'Kept', 'query' => $query])->assertRedirect();
    $kept = viewsOf()['Kept']['state']['query'];
    SavedView::query()->delete();

    return urldecode($kept);
}

afterEach(fn () => MigratedTables::$paths = []);

beforeEach(function () {
    actingAs(user('editor'));
    repairs(fn (Columns $repair): Table => Table::make([
        TextColumn::make($repair->title)->sortable()->searchable()->searchableIndividually()->toggleable(),
        TextColumn::make($repair->minutes)->sortable(),
        TextColumn::make($repair->code)->visibleFor('seeCode')->sortable()->toggleable(),
    ])->filters([SelectFilter::enum($repair->stage)->multiple(), TernaryFilter::make($repair->paid)])->groups([Group::enum($repair->stage), Group::make($repair->code)])->defaultGroup($repair->stage)
        ->tabs([Tab::make('all'), Tab::make('paid')->filter($repair->paid, true)])->board(Board::enum($repair->stage)));
});

it('keeps the state of a list under a name, for its owner alone', function () {
    $layout = ['columnOrder' => ['minutes', 'title', 'code', 'fee', 'title'], 'columnSizing' => ['title' => 4000, 'minutes' => 2, 'code' => 90], 'columnVisibility' => ['title' => false, 'minutes' => false, 'code' => true], 'density' => 'compact', 'pinned' => ['minutes']];
    postJson('/workshop/repairs/saved-views', ['name' => ' Mine ', 'query' => 'sort=-title&page=4', 'layout' => $layout])->assertRedirect()->assertSessionHas('inertia.flash_data.toasts.0.title', 'View saved');

    $mine = viewsOf()['Mine'];
    expect($mine)->toMatchArray(['isDefault' => false, 'isOwn' => true, 'shared' => false])
        ->and($mine['state'])->toEqual(['layout' => ['columnOrder' => ['minutes', 'title'], 'columnSizing' => ['title' => 960, 'minutes' => 48], 'columnVisibility' => ['title' => false], 'density' => 'compact', 'pinned' => ['minutes']], 'query' => 'sort=-title']);
    patchJson("/workshop/repairs/saved-views/{$mine['id']}", ['name' => 'Renamed'])->assertRedirect();
    expect(viewsOf()['Renamed']['state'])->toEqual($mine['state']);

    switchTo(user('writer', 'writer@example.com'));
    expect(viewsOf())->toBe([]);
    patchJson("/workshop/repairs/saved-views/{$mine['id']}", ['name' => 'Taken'])->assertNotFound();
    deleteJson("/workshop/repairs/saved-views/{$mine['id']}")->assertNotFound();
    deleteJson('/workshop/mechanics/saved-views/'.$mine['id'])->assertForbidden();
    expect(SavedView::query()->sole()->name)->toBe('Renamed');
});

it('keeps what the query sets, and nothing that the user has no part of', function (string $query, string $kept) {
    expect(keptOf($query))->toBe($kept);
})->with([
    ['', ''],
    ['search=%20tea&search_columns[title]=a%26b&search_columns[fee]=1&per_page=25&page=3&cursor=x', 'search=tea&search_columns[title]=a&b&per_page=25'],
    ['sort=-code', ''],
    ['sort=minutes,-title,fee', 'sort=minutes,-title'],
    ['group=', 'group='],
    ['group=-stage&tab=paid', 'group=-stage&tab=paid'],
    ['group=code&tab=lost', ''],
    ['filter[stage][]=done&filter[stage][]=waiting&filter[paid]=true&filter[code]=K-9', 'filter[stage][]=done&filter[stage][]=waiting&filter[paid]=1'],
    ['filter[]=', 'filter[]='],
    ['layout=board&limits[done]=40', 'layout=board'],
    ['layout=calendar', ''],
]);

it('shares a view with those who list the resource, where the policy lets its owner', function () {
    postJson('/workshop/repairs/saved-views', ['name' => 'Ours', 'shared' => true])->assertForbidden();
    postJson('/workshop/repairs/saved-views', ['name' => 'Mine'])->assertRedirect();
    patchJson('/workshop/repairs/saved-views/'.viewsOf()['Mine']['id'], ['shared' => true])->assertForbidden();
    expect(data_get(bench('page=1'), 'savedViews.canShare'))->toBeFalse();

    switchTo(user('admin', 'admin@example.com'));
    postJson('/workshop/repairs/saved-views', ['name' => 'Coded', 'query' => 'sort=code&group=code', 'layout' => ['columnOrder' => ['code'], 'columnSizing' => [], 'columnVisibility' => ['code' => false], 'density' => 'comfortable', 'pinned' => []], 'shared' => true, 'isDefault' => true])->assertRedirect();
    expect(data_get(bench('page=1'), 'savedViews.canShare'))->toBeTrue()->and(viewsOf()['Coded'])->toMatchArray(['isDefault' => true, 'isOwn' => true]);

    switchTo(user('writer', 'writer@example.com'));
    expect(viewsOf()['Coded'])->toMatchArray(['isDefault' => false, 'isOwn' => false, 'shared' => true, 'state' => ['layout' => ['columnOrder' => [], 'columnSizing' => [], 'columnVisibility' => [], 'density' => 'comfortable', 'pinned' => []], 'query' => '']]);
    patchJson('/workshop/repairs/saved-views/'.viewsOf()['Coded']['id'], ['shared' => false])->assertNotFound();
    get('/workshop/repairs')->assertOk();
});

it('opens a list without a query on its default view', function () {
    postJson('/workshop/repairs/saved-views', ['name' => 'First', 'query' => 'tab=paid', 'isDefault' => true])->assertRedirect();
    postJson('/workshop/repairs/saved-views', ['name' => 'Second', 'query' => 'filter[stage][]=done', 'isDefault' => true])->assertRedirect();

    get('/workshop/repairs')->assertRedirect('/workshop/repairs?filter%5Bstage%5D%5B%5D=done');
    get('/workshop/repairs?page=2')->assertOk();
    get('/workshop/repairs', ['X-Inertia' => 'true', 'X-Inertia-Version' => version('workshop'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => 'records'])->assertOk();
    expect(viewsOf()['First']['isDefault'])->toBeFalse();
    deleteJson('/workshop/repairs/saved-views/'.viewsOf()['Second']['id'])->assertRedirect();
    get('/workshop/repairs')->assertOk();
});

it('refuses what is no view', function (array $sent, string $key) {
    postJson('/workshop/repairs/saved-views', $sent)->assertUnprocessable()->assertOnlyJsonValidationErrors($key);
})->with([
    [[], 'name'],
    [['name' => ' '], 'name'],
    [['name' => str_repeat('a', 256)], 'name'],
    [['name' => 'A', 'query' => str_repeat('a', 8001)], 'query'],
    [['name' => 'A', 'query' => ['a']], 'query'],
    [['name' => 'A', 'shared' => 'yes'], 'shared'],
    [['name' => 'A', 'layout' => ['columnOrder' => []]], 'layout'],
    [['name' => 'A', 'layout' => ['columnOrder' => [1], 'columnSizing' => [], 'columnVisibility' => [], 'density' => 'compact', 'pinned' => []]], 'layout'],
]);

it('keeps none for a table without them', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->withoutSavedViews());

    postJson('/workshop/repairs/saved-views', ['name' => 'A'])->assertNotFound();
    expect(bench())->toMatchArray(['savedViews' => null]);
});

it('answers the palette with the views of every list that the user opens', function () {
    postJson('/workshop/repairs/saved-views', ['name' => 'Settled', 'query' => 'tab=paid'])->assertRedirect();
    postJson('/workshop/repairs/saved-views', ['name' => 'Coded', 'query' => 'sort=code'])->assertRedirect();
    $other = user('admin', 'admin@example.com')->id;
    $coded = SavedView::query()->firstWhere('name', 'Coded') ?? throw new LogicException;
    foreach ([['user_id' => $other, 'shared' => true, 'name' => 'Again'], ['user_id' => $other, 'name' => 'Hidden'], ['resource' => 'mechanics', 'shared' => true, 'name' => 'Mechanics'], ['resource' => 'gone', 'name' => 'Gone']] as $values) {
        $coded->replicate()->fill($values)->save();
    }

    $links = getJson('/workshop/saved-views')->assertOk()->assertHeader('Cache-Control', 'no-store, private');
    expect($links->json('*.name'))->toBe(['Coded', 'Mechanics', 'Settled', 'Again'])
        ->and($links->json('0.state'))->toBe(['layout' => null, 'query' => ''])
        ->and(Arr::except((array) $links->json('2'), 'id'))->toBe(['isOwn' => true, 'listLabel' => 'Repairs', 'listUrl' => '/workshop/repairs', 'name' => 'Settled', 'state' => ['layout' => null, 'query' => 'tab=paid']])
        ->and($links->json('3.isOwn'))->toBeFalse()
        ->and(data_get(bench('page=1'), 'panel.hasSavedViews'))->toBeTrue();

    switchTo(user('writer', 'writer@example.com'));
    expect(getJson('/workshop/saved-views')->json('*.name'))->toBe(['Again']);
});

it('leaves a view out of the palette whose list has become a page', function () {
    postJson('/workshop/repairs/saved-views', ['name' => 'A'])->assertRedirect();
    SavedView::query()->sole()->update(['resource' => 'overview']);

    getJson('/workshop/saved-views')->assertExactJson([]);
});

it('leaves the views of a table without them out of the palette', function () {
    postJson('/workshop/repairs/saved-views', ['name' => 'A'])->assertRedirect();
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->withoutSavedViews());

    getJson('/workshop/saved-views')->assertExactJson([]);
});

it('is saved, read, changed and deleted with the test kit', function () {
    /** @var WorkshopTestCase $this */
    $repairs = $this->panel('workshop')->resource(RepairResource::class);
    $list = $repairs->query('page', 1);
    $layout = new TableLayout(['minutes', 'title'], new Map, new Map(['title' => false]), TableDensity::Compact, []);

    $repairs->tab('paid')->sort('title')->saveView('Paid', $layout, isDefault: true)->assertRedirect('/workshop/repairs')->assertSessionHasNoErrors();
    $view = $list->index()->savedView('Paid');
    expect($view)->toMatchArray(['isDefault' => true, 'shared' => false])
        ->and(data_get($view, 'state.query'))->toBe('sort=title&tab=paid')
        ->and(data_get($view, 'state.layout.columnVisibility'))->toBe(['title' => false]);

    /** @var string $id */
    $id = $view['id'];
    $repairs->updateView($id, ['name' => 'Settled', 'query' => 'tab=paid', 'layout' => $layout, 'isDefault' => false])->assertRedirect('/workshop/repairs')->assertSessionHasNoErrors();
    expect($list->index()->assertSavedViewMissing('Paid')->savedViews())->toHaveCount(1)
        ->and(fn () => $list->index()->savedView('Paid'))->toThrow(AssertionFailedError::class, 'has no saved view [Paid]. It has Settled.');

    switchTo(user('writer', 'writer@example.com'));
    $list->index()->assertSavedViewMissing('Settled');
    // Another user's isn't found, which the page says in a toast.
    $repairs->deleteView($id)->assertNotified(Status::Danger);
    expect(SavedView::query()->sole()->name)->toBe('Settled');
    switchTo(User::query()->where('role', 'editor')->sole());
    $repairs->deleteView($id)->assertRedirect('/workshop/repairs');
    $list->index()->assertSavedViewMissing('Settled');
});

it('asks for the table that keeps them', function () {
    $findings = fn (): string => json_encode(app(Checkup::class)->reports()['panels'], JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES);
    expect($findings())->not->toContain('[halogen_saved_views]');

    Schema::drop('halogen_saved_views');
    expect($findings())->toContain('The database has no table [halogen_saved_views]: run `php artisan vendor:publish --tag=halogen-saved-views-migrations`, then `php artisan migrate`.');
});
