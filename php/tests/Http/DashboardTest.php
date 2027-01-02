<?php

declare(strict_types=1);

use Halogen\Http\Catalog;
use Halogen\Http\FirstPaint;
use Halogen\Tests\DashboardTestCase;
use Halogen\Tests\Fixtures\Dashboards\ClearReports;
use Halogen\Tests\Fixtures\Dashboards\PendingComments;
use Halogen\Tests\Fixtures\Dashboards\PostsOverview;
use Halogen\Tests\Fixtures\Dashboards\ReportFigures;
use Halogen\Tests\Parity\Corpus;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Session;
use PHPUnit\Framework\ExpectationFailedException;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;
use function Pest\Laravel\get;

uses(DashboardTestCase::class);

/** @return array<string, mixed> */
function dashboard(string $url): array
{
    return wire(propsOf(get($url), 'DashboardProps'));
}

/** @return array<mixed> Each figure of the report by its label. */
function figures(string $query): array
{
    $stats = data_get(dashboard("/admin/reports{$query}"), 'widget:report-figures.stats');

    return array_column((array) $stats, 'value', 'label');
}

it('builds the dashboards of the corpus and their data', function (int $case, string $url, string $widget) {
    actingAs(user('admin'));
    $expected = Corpus::cases('dashboards')[$case];
    $dashboard = Arr::except(Corpus::decode(propsOf(get($url), 'DashboardProps')->dashboard), 'layout');
    // The corpus leaves out what a panel adds, and what each kind of widget gets on a page.
    $dashboard['widgets'] = array_map(fn (mixed $one): array => Arr::except((array) $one, 'columnSpan'), array_slice((array) $dashboard['widgets'], 0, 1));
    $data = get($url, ['X-Inertia' => 'true', 'X-Inertia-Version' => version(), 'X-Inertia-Partial-Component' => 'Halogen/Dashboard', 'X-Inertia-Partial-Data' => "widget:{$widget}"])->json('props');

    expect(Corpus::differences($expected['dashboard'], $dashboard))->toBe([])
        ->and(data_get($data, "widget:{$widget}"))->toBe(data_get($expected, "data.{$widget}"));
})->with([[0, '/admin', 'posts-overview'], [1, '/admin/desk', 'pending-comments']]);

it('adds the panel\'s widgets to the home alone', function () {
    actingAs(user('admin'));

    expect(data_get(dashboard('/admin'), 'dashboard.widgets.*.name'))->toBe(['posts-overview', 'uptime'])
        ->and(data_get(dashboard('/admin/desk'), 'dashboard.widgets.*.name'))->toBe(['pending-comments'])
        ->and(data_get(dashboard('/admin'), 'panel.navigation.0.items.*.label'))->toBe(['Posts', 'Users', 'Desk', 'Reports']);
});

it('names the home as its dashboard is titled, to members alone', function () {
    expect(data_get(pageOf(get('/admin/login')), 'props.panel.homeLabel'))->toBeNull();
    actingAs(user('admin'));

    expect(data_get(dashboard('/admin/desk'), 'panel.homeLabel'))->toBe('Newsroom');
});

it('paints any name of the home first', function (string $name, string $label) {
    $paint = new FirstPaint('Halogen/Dashboard', ['panel' => ['homeLabel' => $name]], Catalog::current());

    expect($paint->groups()[0]['items'][0]['label'])->toBe($label);
})->with([['0', '0'], ['', 'Dashboard']]);

it('reads the filters of the query string, each as its field takes it', function () {
    actingAs($ada = user('admin'));
    [$own] = [article(['author_id' => $ada->id]), article()];

    expect(figures(''))->toBe(['Posts' => 2, 'From' => 'always', 'Featured' => 'no', 'Fee' => 'any', 'Limit' => 10])
        ->and(figures("?filters[author_id]={$own->author_id}&filters[from]=2026-12-01&filters[to]=2026-12-09&filters[featured]=true&filters[fee]=9.50&filters[limit]=20"))
        ->toBe(['Posts' => 1, 'From' => '2026-12-01', 'Featured' => 'yes', 'Fee' => '9.50', 'Limit' => 20]);
    $props = dashboard("/admin/reports?filters[author_id]={$own->author_id}&filters[featured]=true");
    expect($props['filters'])->toBe(['author_id' => $own->author_id, 'featured' => true, 'limit' => 10])
        ->and($props['filterErrors'])->toBe([])->and($props['optionLabels'])->toBe(['author_id' => 'Ada Lovelace']);
});

it('keeps a value that it refuses in the form, with its error, and shows the widgets unfiltered', function (string $query, string $field, mixed $kept) {
    actingAs(user('admin'));
    $former = user('former', 'bob@example.com', 'Bob');
    article();
    $props = dashboard('/admin/reports?'.str_replace('{former}', (string) $former->id, $query));

    expect(array_keys((array) $props['filterErrors']))->toContain($field)
        ->and(data_get($props, "filters.{$field}"))->toEqual($kept === '{former}' ? $former->id : $kept)
        ->and(data_get($props, 'widget:report-figures.stats.0.value'))->toBe(1)
        ->and(data_get($props, 'widget:report-figures.stats.4.value'))->toBe(10)
        ->and($props['optionLabels'])->toBe([]);
})->with([
    'a record that its resource keeps from the user' => ['filters[author_id]={former}', 'author_id', '{former}'],
    'a number over the maximum' => ['filters[limit]=51', 'limit', '51'],
    'text for a number' => ['filters[limit]=many', 'limit', 'many'],
    'a list for one value' => ['filters[limit][]=1', 'limit', ['1']],
    'no date' => ['filters[from]=yesterday%27', 'from', "yesterday'"],
    'no switch' => ['filters[featured]=perhaps', 'featured', 'perhaps'],
]);

it('takes nothing for a filter that the user doesn\'t see', function () {
    actingAs(user('editor'));
    $props = dashboard('/admin/reports?filters[fee]=9.50&filters=no&filters[unknown]=1');

    expect(figures('?filters[fee]=9.50')['Fee'])->toBe('any')
        ->and(data_get($props, 'dashboard.filters.components.*.name'))->not()->toContain('fee')
        ->and(data_get($props, 'dashboard.widgets.*.name'))->toBe(['report-figures'])
        ->and($props['filters'])->toBe(['featured' => false, 'limit' => 10]);
});

it('answers the options of a filter to those who open the page', function () {
    article(['author_id' => user('writer', 'grace@example.com', 'Grace Hopper')->id]);
    actingAs(user('admin'));
    get('/admin/reports/fields/author_id/options?search=grace')->assertOk()->assertJsonPath('0.label', 'Grace Hopper');
    get('/admin/reports/fields/title/options')->assertNotFound();
    Session::flush();
    actingAs(user('guest-writer', 'bob@example.com'));
    get('/admin/reports/fields/author_id/options?search=grace')->assertForbidden();
});

it('keeps the page from those whom its ability refuses', function () {
    actingAs(user('guest-writer'));

    get('/admin/reports')->assertForbidden();
    expect(data_get(dashboard('/admin'), 'panel.navigation.*.items.*.label'))->not()->toContain('Reports');
    from('/admin')->post('/admin/reports/actions/clear-reports')->assertForbidden();
});

it('runs an action of the header under its own ability', function () {
    actingAs(user('editor'));
    expect(dashboard('/admin/reports')['actionStates'])->toBe(['archive' => ['url' => 'http://localhost/admin/desk?section=news']]);
    from('/admin/reports')->post('/admin/reports/actions/clear-reports')->assertForbidden();
    Session::flush();
    actingAs(user('admin', 'bob@example.com'));
    expect(dashboard('/admin/reports')['actionStates'])->toHaveKey('clear-reports');
    from('/admin/reports')->post('/admin/reports/actions/clear-reports')->assertRedirect('/admin/reports');
});

it('reads widgets through the test kit', function () {
    /** @var DashboardTestCase $this */
    actingAs(user('editor'));
    $this->panel()->get('reports')->assertWidgetVisible(ReportFigures::class)->assertWidgetHidden(PendingComments::class)->assertPageActionHidden(ClearReports::class);

    expect($this->panel()->widgetData(ReportFigures::class, 'reports?filters[limit]=3'))->toHaveKey('stats.4.value', 3)
        ->and($this->panel()->widgetData(PostsOverview::class))->toHaveKey('stats.0.value', 112)
        ->and(fn () => $this->panel()->get()->assertWidgetVisible(ReportFigures::class))->toThrow(ExpectationFailedException::class, 'should show the widget [report-figures]')
        ->and(fn () => $this->panel()->get('reports')->assertPageActionVisible(ClearReports::class))->toThrow(ExpectationFailedException::class, 'should have the page action [clear-reports]');
    Session::flush();
    actingAs(user('admin', 'admin@example.com'));
    $this->panel()->get('reports')->assertPageActionVisible(ClearReports::class)->assertPageActionEnabled(ClearReports::class);
});
