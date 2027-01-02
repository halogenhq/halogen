<?php

declare(strict_types=1);

use Halogen\Tests\Contract\Contract;
use Halogen\Tests\DeskTestCase;
use Halogen\Tests\Fixtures\Desk\LatestStories;
use Halogen\Tests\Fixtures\Desk\StoryFigures;
use Halogen\Tests\Fixtures\Models\Post;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\Exceptions;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Session;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;

uses(DeskTestCase::class);

beforeEach(function () {
    Date::setTestNow('2026-12-09 15:30:00');
    StoryFigures::$runs = 0;
});

/** @return array<string, mixed> What a partial reload of the widget gives, which holds the contract. */
function widget(string $url, string $component, string $name, string $definition): array
{
    $answer = get($url, ['X-Inertia' => 'true', 'X-Inertia-Version' => version('desk'), 'X-Inertia-Partial-Component' => "Halogen/Resources/{$component}", 'X-Inertia-Partial-Data' => "widget:{$name}"])->assertOk();
    $props = data_get(json_decode((string) $answer->getContent()), 'props');
    assert($props instanceof stdClass);
    unset($props->errors);
    $data = $props->{"widget:{$name}"} ?? null;
    assert($data instanceof stdClass);
    expect(array_keys((array) $props))->toBe(["widget:{$name}"])->and(Contract::problems("contract/v1/schema.schema.json#/\$defs/{$definition}", $data))->toBe([]);

    return wire($data);
}

it('places the widgets of a list, whose data loads after it', function () {
    actingAs(user('admin'));
    $page = pageOf(get('/desk/stories')->assertOk());
    $props = wire(propsOf(get('/desk/stories'), 'ResourcesIndexProps'));

    expect($props['headerWidgets'])->toBe([
        ['component' => 'StatsOverviewWidget', 'name' => 'story-figures', 'columnSpan' => ['default' => 'full']],
        ['component' => 'ChartWidget', 'name' => 'story-trend', 'columnSpan' => ['default' => 1, 'xl' => 2], 'heading' => 'Stories of the week', 'placeholderHeight' => 320, 'pollingInterval' => 30000, 'visibleFrom' => 'md', 'whenVisible' => true],
    ])->and($props['footerWidgets'])->toBe([])
        ->and(array_filter(array_keys($props), fn (string $prop): bool => str_starts_with($prop, 'widget:')))->toBe([])
        ->and(data_get($page, 'deferredProps.story-figures'))->toBe(['widget:story-figures'])
        ->and(data_get($page, 'deferredProps.story-trend'))->toBeNull();
});

it('computes the figures of what the resource lets the user reach', function () {
    actingAs(user('admin'));
    article(['published_at' => '2026-12-05', 'fee' => '10.50']);
    article(['published_at' => '2026-11-20', 'fee' => '1.00']);
    article(['published_at' => '2026-12-08', 'fee' => '99.00', 'title' => 'Secret']);

    $stats = widget('/desk/stories?search=rust', 'Index', 'story-figures', 'StatsOverview')['stats'];
    expect(data_get($stats, '*.value'))->toBe([2, '11.50', 'rust'])
        ->and(data_get($stats, '0.range'))->toBe('30d')
        ->and(data_get($stats, '1.url'))->toBe('http://localhost/desk/stories?filter%5Bfeatured%5D=true')
        ->and(data_get(widget('/desk/stories?story-figures[range]=7d', 'Index', 'story-figures', 'StatsOverview'), 'stats.0'))->toMatchArray(['value' => 1, 'range' => '7d', 'comparison' => ['change' => null, 'days' => 7]]);
});

it('gives a chart the choice that it offers, or the first', function () {
    actingAs(user('admin'));
    $length = fn (string $query): int => count((array) widget("/desk/stories{$query}", 'Index', 'story-trend', 'Chart')['labels']);

    expect($length(''))->toBe(7)->and($length('?story-trend[filter]=month'))->toBe(30)->and($length('?story-trend[filter]=century'))->toBe(7)->and($length('?story-trend[filter][]=month'))->toBe(7)->and($length('?story-trend=month'))->toBe(7);
});

it('names no widget to a user who may not see it, and gives them no data of it', function () {
    actingAs(user('editor'));
    $props = wire(propsOf(get('/desk/stories'), 'ResourcesIndexProps'));

    expect(data_get($props, 'headerWidgets.*.name'))->toBe(['story-figures']);
    get('/desk/stories', ['X-Inertia' => 'true', 'X-Inertia-Version' => version('desk'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => 'widget:story-trend'])
        ->assertOk()->assertJsonMissingPath('props.widget:story-trend');
});

it('asks the policy about the record of the page', function () {
    $writer = user('writer', 'writer@example.com', 'Bob');
    [$own, $other] = [article(['author_id' => $writer->id]), article()];
    actingAs($writer);

    $props = wire(propsOf(get("/desk/stories/{$own->id}"), 'ResourcesViewProps'));
    expect(data_get($props, 'headerWidgets.0'))->toBe(['component' => 'Byline', 'name' => 'byline', 'eager' => true])
        ->and($props['widget:byline'])->toBe(['author' => 'Bob'])
        ->and(array_key_exists('widget:byline', wire(propsOf(get("/desk/stories/{$other->id}"), 'ResourcesViewProps'))))->toBeFalse();
});

it('shows the page without the data of a widget that fails', function () {
    config(['app.debug' => false]);
    actingAs(user('admin'));
    $broken = article(['title' => 'Broken']);
    $page = pageOf(get("/desk/stories/{$broken->id}")->assertOk());

    expect(data_get($page, 'rescuedProps'))->toBe(['widget:byline'])->and(data_get($page, 'props.headerWidgets.0.name'))->toBe('byline');
});

it('says why a widget fails in debug mode', function () {
    config(['app.debug' => true]);
    Exceptions::fake();
    actingAs(user('admin'));
    $broken = article(['title' => 'Broken']);
    $page = pageOf(get("/desk/stories/{$broken->id}")->assertOk());

    Exceptions::assertReported(fn (RuntimeException $failure): bool => $failure->getMessage() === 'No byline.');
    expect($page)->not->toHaveKey('rescuedProps')->and(data_get($page, 'props.widget:byline'))->toEqual((object) ['widgetError' => 'No byline.']);
});

it('lists the records of a resource, within its query and as its policy lets', function () {
    actingAs(user('admin'));
    $own = article(['published_at' => '2026-12-09']);
    [$old] = array_map(fn (string $at): Post => article(['published_at' => $at, 'title' => $at]), ['2026-12-02', '2026-12-08', '2026-12-01']);
    article(['title' => 'Secret', 'published_at' => '2026-12-10']);

    $data = widget("/desk/stories/{$own->id}?latest-stories[page]=2&latest-stories[per_page]=100&latest-stories[sort]=title", 'View', 'latest-stories', 'TableWidgetData');
    expect(data_get($data, 'records.data.*.title'))->toBe(['2026-12-08', '2026-12-02'])
        ->and($data['paginated'])->toBeFalse()
        ->and(data_get($data, 'resource.table.toolbarActions'))->toBe([])
        ->and(data_get($data, 'resource.table.recordActions.0.name'))->toBe('publish')
        ->and(data_get($data, "can.{$old->id}"))->toBe(['view', 'update', 'delete'])
        ->and($data)->not->toHaveKey('recordUrls');
});

it('offers the page size of a widget beside those of its table', function () {
    actingAs(user('admin'));
    $own = article();
    array_map(fn (int $day): Post => article(['published_at' => "2026-12-0{$day}"]), [1, 2, 3, 4]);
    LatestStories::$perPage = 3;

    $data = widget("/desk/stories/{$own->id}", 'View', 'latest-stories', 'TableWidgetData');
    expect(data_get($data, 'records.data'))->toHaveCount(3)
        ->and(data_get($data, 'resource.table.paginationPageOptions'))->toBe([3, 10, 25, 50, 100])
        ->and(data_get(widget("/desk/stories/{$own->id}?latest-stories[per_page]=3", 'View', 'latest-stories', 'TableWidgetData'), 'records.data'))->toHaveCount(3)
        ->and(data_get(widget("/desk/stories/{$own->id}?latest-stories[per_page]=10", 'View', 'latest-stories', 'TableWidgetData'), 'records.data'))->toHaveCount(4);
})->after(fn () => LatestStories::$perPage = null);

it('searches no table of a widget that leaves the search out', function () {
    actingAs(user('admin'));
    $own = article();
    article(['title' => 'Rust', 'published_at' => '2026-12-02']);

    $data = widget("/desk/stories/{$own->id}?latest-stories[search]=Go&latest-stories[search_columns][title]=Go", 'View', 'latest-stories', 'TableWidgetData');
    expect(data_get($data, 'records.data.*.title'))->toBe(['Rust'])
        ->and(data_get($data, 'query.search'))->toBeNull()
        ->and(data_get($data, 'resource.table'))->not->toHaveKey('searchable')
        ->and(data_get($data, 'resource.table.columns.0.searchable'))->toBeFalse();
});

it('hides a table of records that the user may not list', function () {
    $post = article();
    actingAs(user('admin'));
    Gate::before(fn ($user, string $ability): ?bool => $ability === 'viewAny' ? false : null);

    expect(wire(propsOf(get("/desk/stories/{$post->id}"), 'ResourcesViewProps'))['footerWidgets'])->toBe([]);
});

it('keeps the figures of each user, view and language for as long as they are fresh', function () {
    config(['cache.default' => 'array']);
    actingAs(user('admin'));
    $count = fn (string $query = ''): mixed => data_get(widget("/desk/stories{$query}", 'Index', 'story-figures', 'StatsOverview'), 'stats.0.value');

    expect($count())->toBe(0);
    article(['published_at' => '2026-12-09']);
    expect($count())->toBe(0)->and(StoryFigures::$runs)->toBe(1)
        ->and($count('?story-figures[range]=7d'))->toBe(1)
        ->and($count('?search=rust'))->toBe(1);
    Session::flush();
    actingAs(user('admin', 'bob@example.com'));
    expect($count())->toBe(1)->and(StoryFigures::$runs)->toBe(4);
});

it('answers stale figures and computes them again after the response', function () {
    config(['cache.default' => 'array']);
    actingAs(user('admin'));
    $count = fn (): mixed => data_get(widget('/desk/stories', 'Index', 'story-figures', 'StatsOverview'), 'stats.0.value');
    $count();
    article(['published_at' => '2026-12-09']);
    Date::setTestNow('2026-12-09 15:32:00');

    expect($count())->toBe(0)->and(StoryFigures::$runs)->toBe(2)->and($count())->toBe(1)->and(StoryFigures::$runs)->toBe(2);
});
