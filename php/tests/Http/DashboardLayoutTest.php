<?php

declare(strict_types=1);

use Halogen\DashboardLayouts\DashboardLayout;
use Halogen\Doctor\Checkup;
use Halogen\Tests\DashboardTestCase;
use Halogen\Tests\MigratedTables;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;
use Illuminate\Support\Facades\Session;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\delete;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\putJson;

uses(DashboardTestCase::class);

afterEach(fn () => MigratedTables::$paths = []);

/** @return array{array<mixed>, array<mixed>, bool|null} The names that a page shows, those that it offers, and whether the user has a layout. */
function arrangement(string $url): array
{
    $dashboard = wire(propsOf(get($url), 'DashboardProps'))['dashboard'];

    /** @var array{array<mixed>, array<mixed>, bool|null} */
    return [data_get($dashboard, 'widgets.*.name'), data_get($dashboard, 'layout.hidden.*.name'), data_get($dashboard, 'layout.customized')];
}

/** @param list<string|array<string, mixed>> $widgets */
function arrange(string $url, array $widgets, string ...$hidden): void
{
    from('/admin/reports?filters[limit]=3')->put($url, ['widgets' => array_map(fn (string|array $widget): array => is_string($widget) ? ['name' => $widget] : $widget, $widgets), 'hidden' => $hidden])
        ->assertRedirect('/admin/reports?filters[limit]=3');
}

it('shows and offers what the user arranged, until they reset it', function () {
    actingAs(user('admin'));
    expect(arrangement('/admin'))->toBe([['posts-overview', 'uptime'], [], null])
        ->and(arrangement('/admin/reports'))->toBe([['report-figures', 'pending-comments'], ['uptime'], null]);

    arrange('/admin/reports/layout', ['uptime', ['name' => 'pending-comments', 'columnSpan' => 'full']], 'report-figures');
    expect(arrangement('/admin/reports'))->toBe([['uptime', 'pending-comments'], ['report-figures'], true])
        ->and(arrangement('/admin'))->toBe([['posts-overview', 'uptime'], [], null])
        ->and(data_get(wire(propsOf(get('/admin/reports'), 'DashboardProps')), 'dashboard.widgets.1.columnSpan'))->toBe(['default' => 'full'])
        ->and(DashboardLayout::query()->sole()->widgets)->toBe([['name' => 'uptime'], ['name' => 'pending-comments', 'columnSpan' => 'full'], ['name' => 'report-figures', 'hidden' => true]]);

    Session::flush();
    actingAs(user('admin', 'bob@example.com'));
    expect(arrangement('/admin/reports'))->toBe([['report-figures', 'pending-comments'], ['uptime'], null]);
    delete('/admin/reports/layout')->assertRedirect('/admin/reports?filters[limit]=3');
    expect(DashboardLayout::query()->count())->toBe(1);
});

it('keeps one layout, whichever tab writes it last', function () {
    actingAs(user('admin'));
    arrange('/admin/layout', ['uptime', 'posts-overview']);
    $first = DashboardLayout::query()->sole();
    arrange('/admin/layout', ['posts-overview'], 'uptime');

    $layout = DashboardLayout::query()->sole();
    expect($layout->id)->toBe($first->id)->and($layout->created_at)->not()->toBeNull()
        ->and(arrangement('/admin'))->toBe([['posts-overview'], ['uptime'], true]);
    from('/admin')->delete('/admin/layout')->assertRedirect('/admin');
    expect(arrangement('/admin'))->toBe([['posts-overview', 'uptime'], [], null]);
});

it('runs no query for a widget that the page doesn\'t show or ask for', function () {
    actingAs(user('admin'));
    article();
    $posts = function (string ...$only): int {
        DB::flushQueryLog();
        get('/admin/reports', $only === [] ? [] : ['X-Inertia' => 'true', 'X-Inertia-Version' => version(), 'X-Inertia-Partial-Component' => 'Halogen/Dashboard', 'X-Inertia-Partial-Data' => implode(',', $only)])->assertOk();

        return count(array_filter(array_column(DB::getQueryLog(), 'query'), fn (string $query): bool => str_contains($query, 'count(*)') && str_contains($query, 'posts')));
    };
    DB::enableQueryLog();
    expect($posts())->toBe(1)->and($posts('dashboard'))->toBe(0)->and($posts('widget:report-figures'))->toBe(1);

    arrange('/admin/reports/layout', ['pending-comments'], 'report-figures', 'uptime');
    expect($posts())->toBe(0)->and($posts('widget:report-figures'))->toBe(0);
});

it('neither tells nor loses a widget that the user may not see', function () {
    actingAs($ada = user('admin'));
    arrange('/admin/reports/layout', ['uptime', 'pending-comments', 'report-figures']);
    $ada->update(['role' => 'editor']);
    expect(arrangement('/admin/reports'))->toBe([['uptime', 'report-figures'], [], true]);
    arrange('/admin/reports/layout', ['report-figures', 'uptime', 'pending-comments', 'unknown']);
    expect(DashboardLayout::query()->sole()->widgets)->toBe([['name' => 'report-figures'], ['name' => 'uptime'], ['name' => 'pending-comments']]);
});

it('refuses what is no layout', function (array $sent) {
    actingAs(user('admin'));
    putJson('/admin/reports/layout', $sent)->assertUnprocessable();
    expect(DashboardLayout::query()->count())->toBe(0);
})->with([
    'nothing' => [[]],
    'no hidden' => [['widgets' => []]],
    'a widget without a name' => [['widgets' => [['columnSpan' => 1]], 'hidden' => []]],
    'no list' => [['widgets' => ['a' => ['name' => 'uptime']], 'hidden' => []]],
    'a width of none' => [['widgets' => [['name' => 'uptime', 'columnSpan' => 0]], 'hidden' => []]],
    'a width over the widest' => [['widgets' => [['name' => 'uptime', 'columnSpan' => 256]], 'hidden' => []]],
    'a width of another kind' => [['widgets' => [['name' => 'uptime', 'columnSpan' => 'half']], 'hidden' => []]],
    'a name twice' => [['widgets' => [['name' => 'uptime'], ['name' => 'uptime']], 'hidden' => []]],
    'a name shown and hidden' => [['widgets' => [['name' => 'uptime']], 'hidden' => ['uptime']]],
    'a name hidden twice' => [['widgets' => [], 'hidden' => ['uptime', 'uptime']]],
    'too many' => [['widgets' => [], 'hidden' => array_map(strval(...), range(1, 201))]],
]);

it('takes no layout of a dashboard that has none, or from those who can\'t open it', function () {
    actingAs(user('admin'));
    expect(arrangement('/admin/desk'))->toBe([['pending-comments'], null, null]);
    putJson('/admin/desk/layout', ['widgets' => [], 'hidden' => []])->assertMethodNotAllowed();
    Session::flush();
    actingAs(user('guest-writer', 'bob@example.com'));
    putJson('/admin/reports/layout', ['widgets' => [], 'hidden' => []])->assertForbidden();
    expect(DashboardLayout::query()->count())->toBe(0);
});

it('asks for the table that keeps them', function () {
    $findings = fn (): string => json_encode(app(Checkup::class)->reports()['panels'], JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES);
    expect($findings())->not->toContain('[halogen_dashboard_layouts]');

    Schema::drop('halogen_dashboard_layouts');
    expect($findings())->toContain('The database has no table [halogen_dashboard_layouts]: run `php artisan vendor:publish --tag=halogen-dashboard-layouts-migrations`, then `php artisan migrate`.');
});
