<?php

declare(strict_types=1);

use Halogen\Tests\Fixtures\Harbor\Boat;
use Halogen\Tests\Fixtures\Harbor\Pier;
use Halogen\Tests\Fixtures\Harbor\Tides;
use Halogen\Tests\HarborTestCase;
use Illuminate\Support\Facades\Session;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\travelTo;

uses(HarborTestCase::class);

/** @return array<mixed> */
function pierPage(Pier $pier): array
{
    return (array) get("/harbor/piers/{$pier->id}")->assertOk()->inertiaProps('record');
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

    $record = (array) get("/harbor/piers/{$pier->id}{$page}")->assertOk()->inertiaProps('record');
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

it('peeks at a related record that the user may view', function () {
    [$north, $navy] = [Pier::create(['name' => 'North', 'notes' => 'Mind the step']), Pier::create(['name' => 'Navy'])];
    [$ada, $bea, $cleo] = array_map(fn (?Pier $pier): Boat => Boat::create(['name' => 'Ada', 'pier_id' => $pier?->id]), [$north, $navy, null]);
    actingAs(user('editor'));

    $url = "http://localhost/harbor/piers/{$north->id}/peek?entries%5B%5D=notes&entries%5B%5D=name&entries%5B%5D=boats_count";
    expect(get("/harbor/boats/{$ada->id}")->inertiaProps('record'))->toHaveKey('$peeks', ['pier__name' => $url])
        ->and(get("/harbor/boats/{$bea->id}")->inertiaProps('record'))->not->toHaveKey('$peeks')
        ->and(get("/harbor/boats/{$cleo->id}")->inertiaProps('record'))->not->toHaveKey('$peeks');

    $peek = getJson($url)->assertOk()->assertHeader('Cache-Control', 'no-store, private');
    expect($peek->json('infolist.components.*.name'))->toBe(['notes', 'name', 'boats_count'])
        ->and($peek->json('states.values'))->toEqual(['notes' => 'Mind the step', 'name' => 'North', 'boats_count' => 1, '$maxValues' => ['boats_count' => 10]]);
    getJson("/harbor/piers/{$navy->id}/peek")->assertForbidden();
    $whole = getJson("/harbor/piers/{$north->id}/peek")->assertOk();
    expect($whole->json('states.values'))->not->toHaveKey('notes')->and(json_encode($whole->json('infolist')))->not->toContain('Notes');
});
