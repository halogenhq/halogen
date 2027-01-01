<?php

declare(strict_types=1);

use Halogen\Support\JsonFiles;
use Halogen\Tests\Fixtures\Marina\Boat;
use Halogen\Tests\Fixtures\Marina\Pier;
use Halogen\Tests\Fixtures\Marina\Tides;
use Halogen\Tests\MarinaTestCase;
use Illuminate\Database\Events\QueryExecuted;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Session;
use Inertia\Testing\AssertableInertia;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\travelTo;

uses(MarinaTestCase::class);

/** @return array<mixed> */
function pierPage(Pier $pier): array
{
    return (array) get("/marina/piers/{$pier->id}")->assertOk()->inertiaProps('record');
}

it('fills a bar at a column, a number or what a closure returns', function () {
    $pier = Pier::create(['name' => 'North', 'berths' => 8, 'taken' => 3, 'depth' => 12.5]);
    Boat::create(['name' => 'Ada', 'pier_id' => $pier->id, 'weight' => '120.50']);
    actingAs(user('admin'));

    expect(pierPage($pier))->toMatchArray(['taken' => 3, 'depth' => 12.5, 'boats_count' => 1, 'boats_sum_weight' => 120.5, '$maxValues' => ['taken' => 8, 'boats_count' => 10]])
        ->and(pierPage(Pier::create(['name' => 'Dry', 'berths' => 0])))->not->toHaveKey('$maxValues');
});

it('keeps the maximum of a column that the user may not see', function (string $page) {
    $pier = Pier::create(['name' => 'North', 'berths' => 8, 'taken' => 3]);
    actingAs(user('editor'));

    $record = (array) get("/marina/piers/{$pier->id}{$page}")->assertOk()->inertiaProps('record');
    expect($record)->toHaveKey('taken', 3)->and($record)->not->toHaveKey('berths')
        ->and((array) ($record['$maxValues'] ?? []))->not->toHaveKey('taken');
})->with(['the View page' => '', 'the edit page' => '/edit']);

it('draws the related records that the user reaches over time', function () {
    travelTo('2026-03-15 12:00:00');
    [$north, $south] = [Pier::create(['name' => 'North']), Pier::create(['name' => 'South'])];
    foreach (['2026-01-31 23:59:59' => false, '2026-03-01 00:00:00' => false, '2026-03-02 10:00:00' => false, '2026-03-03 10:00:00' => true, '2025-12-31 23:59:59' => false] as $at => $scrapped) {
        Boat::create(['name' => 'Ada', 'pier_id' => $north->id, 'moored_at' => $at, 'scrapped' => $scrapped]);
    }
    Boat::create(['name' => 'Bea', 'pier_id' => $south->id, 'moored_at' => '2026-02-10 10:00:00']);
    actingAs($admin = user('admin'));
    $north->wardens()->attach($admin);

    expect(pierPage($north))->toMatchArray(['boats_trend_moored_at' => [1, 0, 2], 'wardens_trend_created_at' => [0, 1]])
        ->and(pierPage($south))->toMatchArray(['boats_trend_moored_at' => [0, 1, 0], 'wardens_trend_created_at' => [0, 0]]);
    Session::flush();
    actingAs(user('visitor', 'visitor@example.com'));
    expect(pierPage($north))->toMatchArray(['boats_trend_moored_at' => null, 'boats_count' => null, 'boats_sum_weight' => null]);
});

it('draws the numbers that another service holds of the record', function () {
    actingAs(user('admin'));

    expect(pierPage($north = Pier::create(['name' => 'North'])))->toHaveKey('tides', [1.5, 0.5, 2])
        ->and(pierPage(Pier::create(['name' => 'Dry'])))->toHaveKey('tides', null)
        ->and(Tides::$asked[0])->toBe([$north->id]);
});

it('shows the images that one call loads by their names', function () {
    [$north, $dry] = [Pier::create(['name' => 'North']), Pier::create(['name' => 'Dry'])];
    actingAs(user('admin'));
    $photos = [['name' => 'North', 'url' => '/pier.jpg', 'caption' => 'Photo by Ada Lovelace'], ['name' => 'Depths.pdf']];

    expect(pierPage($north))->toHaveKey('photos', $photos)->and(pierRows()['North'])->not->toHaveKey('photos');
    $loaded = getJson('/marina/piers', ['X-Inertia' => 'true', 'X-Inertia-Version' => version('marina'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => 'lazyStates']);
    expect($loaded->json("props.lazyStates.{$north->id}.photos"))->toBe($photos)->and($loaded->json("props.lazyStates.{$dry->id}.photos"))->toBe([]);
});

it('peeks at a related record that the user may view', function () {
    [$north, $navy] = [Pier::create(['name' => 'North', 'notes' => 'Mind the step']), Pier::create(['name' => 'Navy'])];
    [$ada, $bea, $cleo] = array_map(fn (?Pier $pier): Boat => Boat::create(['name' => 'Ada', 'pier_id' => $pier?->id]), [$north, $navy, null]);
    actingAs(user('editor'));

    $url = "http://localhost/marina/piers/{$north->id}/peek?entries%5B%5D=notes&entries%5B%5D=name&entries%5B%5D=boats_count";
    expect(get("/marina/boats/{$ada->id}")->inertiaProps('record'))->toHaveKey('$peeks', ['pier__name' => $url])
        ->and(get("/marina/boats/{$bea->id}")->inertiaProps('record'))->not->toHaveKey('$peeks')
        ->and(get("/marina/boats/{$cleo->id}")->inertiaProps('record'))->not->toHaveKey('$peeks');

    $peek = getJson($url)->assertOk()->assertHeader('Cache-Control', 'no-store, private');
    expect($peek->json('infolist.components.*.name'))->toBe(['notes', 'name', 'boats_count'])
        ->and($peek->json('states.values'))->toEqual(['notes' => 'Mind the step', 'name' => 'North', 'boats_count' => 1, '$maxValues' => ['boats_count' => 10]]);
    getJson("/marina/piers/{$navy->id}/peek")->assertForbidden();
    $whole = getJson("/marina/piers/{$north->id}/peek")->assertOk();
    expect($whole->json('states.values'))->not->toHaveKey('notes')->and(json_encode($whole->json('infolist')))->not->toContain('Notes');
});

/** @return array<string, array<string, array<mixed>>> The list's rows, by name. */
function pierRows(string $of = 'piers'): array
{
    /** @var array<string, array<string, array<mixed>>> */
    return array_column((array) data_get(wire(get("/marina/{$of}")->assertOk()->inertiaProps('records')), 'data'), null, 'name');
}

it('fills the bars of a list, and keeps the maximum of a column that the user may not see', function () {
    $north = Pier::create(['name' => 'North', 'berths' => 8, 'taken' => 3]);
    Pier::create(['name' => 'Dry', 'berths' => 0, 'taken' => 1]);
    Boat::create(['name' => 'Ada', 'pier_id' => $north->id, 'weight' => '120.50']);
    actingAs(user('admin'));

    $rows = pierRows();
    expect($rows['North'])->toMatchArray(['taken' => 3, 'boats_count' => 1, 'boats_sum_weight' => 120.5])
        ->and($rows['North']['$maxValues'])->toEqual(['taken' => 8, 'boats_count' => 10])
        ->and($rows['North'])->not->toHaveKey('berths')
        ->and($rows['Dry'])->not->toHaveKey('$maxValues')
        ->and($rows['Dry']['$cells'])->toHaveKey('boats_count', ['description' => 'No limit', 'tooltip' => 'Boats moored here']);
    Session::flush();
    actingAs(user('editor', 'editor@example.com'));
    expect(pierRows()['North']['$maxValues'])->toEqual(['boats_count' => 10]);
});

it('draws a line in each row of a list, with one query and one call', function () {
    travelTo('2026-03-15 12:00:00');
    [$north, $south] = [Pier::create(['name' => 'North']), Pier::create(['name' => 'South'])];
    Boat::create(['name' => 'Ada', 'pier_id' => $north->id, 'moored_at' => '2026-03-01 00:00:00']);
    Boat::create(['name' => 'Bea', 'pier_id' => $north->id, 'moored_at' => '2026-01-02 00:00:00', 'scrapped' => true]);
    actingAs(user('admin'));
    [Tides::$asked, $queries] = [[], 0];
    DB::listen(function (QueryExecuted $query) use (&$queries): void {
        $queries += str_contains($query->sql, 'moored_at') ? 1 : 0;
    });

    $rows = pierRows();
    expect($rows['North'])->toHaveKey('boats_trend_moored_at', [0, 0, 1])->and($rows['South'])->toHaveKey('boats_trend_moored_at', [0, 0, 0])
        ->and($rows['North'])->not->toHaveKey('tides')
        ->and($queries)->toBe(1)->and(Tides::$asked)->toBe([]);
    $loaded = getJson('/marina/piers', ['X-Inertia' => 'true', 'X-Inertia-Version' => version('marina'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => 'lazyStates']);
    expect($loaded->json("props.lazyStates.{$north->id}.tides"))->toBe([1.5, 0.5, 2])->and(Tides::$asked)->toHaveCount(1);
    Session::flush();
    actingAs(user('visitor', 'visitor@example.com'));
    expect(pierRows()['North'])->toHaveKey('boats_trend_moored_at', null);
});

it('peeks at the related records of a list that the user may view', function () {
    [$north, $navy] = [Pier::create(['name' => 'North']), Pier::create(['name' => 'Navy'])];
    foreach (['Ada' => $north, 'Bea' => $navy, 'Cleo' => null] as $name => $pier) {
        Boat::create(['name' => $name, 'pier_id' => $pier?->id]);
    }
    actingAs(user('editor'));

    $rows = pierRows('boats');
    expect(data_get($rows, 'Ada.$cells.pier__name.peek'))->toBe("http://localhost/marina/piers/{$north->id}/peek?entries%5B%5D=notes")
        ->and(data_get($rows, 'Bea.$cells.pier__name'))->toBe(['url' => "http://localhost/marina/piers/{$navy->id}/edit"])
        ->and($rows['Cleo'])->not->toHaveKey('$cells');
});

it('passes the checks of a deploy, which cache nothing of what the closures hold', function () {
    Pier::create(['name' => 'Closed', 'berths' => 8, 'taken' => 3]);
    try {
        expect(Artisan::call('halogen:cache'))->toBe(0);
        Artisan::call('halogen:doctor', ['--json' => true]);
        expect(data_get(json_decode(Artisan::output(), true), 'panels.0.findings'))->toBe([]);
        actingAs(user('admin'));
        expect(get('/marina/piers')->assertOk()->inertiaProps('records.data'))->toHaveCount(1);
        get('/marina/piers/'.Pier::query()->sole()->id.'/edit')->assertOk()->assertInertia(fn (AssertableInertia $page) => $page->where('resource.form.locked', true)->etc());
    } finally {
        app(JsonFiles::class)->forget();
    }
});
