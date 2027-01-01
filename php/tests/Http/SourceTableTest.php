<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Http\PageResource;
use Halogen\Table\CustomSummary;
use Halogen\Table\Group;
use Halogen\Table\SelectFilter;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TextInputColumn;
use Halogen\Tests\Fixtures\Studio\AboutPage;
use Halogen\Tests\Fixtures\Studio\Rate;
use Halogen\Tests\Fixtures\Studio\RateSource;
use Halogen\Tests\StudioTestCase;
use Illuminate\Support\Facades\DB;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;

uses(StudioTestCase::class);

beforeEach(function () {
    [RateSource::$answer, RateSource::$table] = [null, null];
    actingAs(user('admin'));
});

/** @return array<string, mixed> */
function rates(string $query = ''): array
{
    /** @var array<string, mixed> */
    return data_get(wire(propsOf(get("/studio/about?{$query}")->assertOk(), 'PagesShowProps')), 'table');
}

/**
 * What a start refuses of the source and its table.
 *
 * @param  Closure(Columns<Rate>): Table  $table
 */
function sourceProblems(Closure $table): string
{
    RateSource::$table = $table;
    $problems = startProblems([new PageResource(new AboutPage)]);

    return implode("\n", array_filter($problems, fn (string $problem): bool => str_contains($problem, RateSource::class)));
}

it('shows the rows of a source, in the order that it gives', function () {
    $asked = [];
    RateSource::$answer = function (SourceQuery $query) use (&$asked): SourcePage {
        $asked[] = $query;

        return new SourcePage([new Rate(['service' => 'Ground', 'price' => '4.5', 'days' => 3, 'margin' => '1']), new Rate(['service' => 'Air', 'price' => 19, 'days' => 1])], 3);
    };
    $table = rates();

    expect($table)->toMatchArray(['can' => [], 'recordActions' => [], 'paginated' => true])
        ->and(data_get($table, 'records.data'))->toEqual([
            ['service' => 'Ground', 'price' => '4.50', 'days' => 3, 'speed' => 'Slow'],
            ['service' => 'Air', 'price' => '19.00', 'days' => 1, 'speed' => 'Overnight'],
        ])
        ->and(data_get($table, 'resource.recordRouteKeyName'))->toBe('service')
        ->and(data_get($table, 'records.total'))->toBe(3)
        ->and(data_get($table, 'records.next_page_url'))->toEndWith('/studio/about?table%5Bpage%5D=2')
        ->and(data_get($table, 'summaries'))->toEqual(['all' => null, 'page' => ['price' => ['sum' => '23.50']]])
        ->and($asked)->toEqual([new SourceQuery(null, ['service'], ['price' => SortDirection::Ascending, 'service' => SortDirection::Ascending], [], 1, 2)])
        ->and($asked[0]->limit())->toBe(3);
});

it('asks the source for what the table offers to the user alone', function () {
    $asked = null;
    RateSource::$answer = function (SourceQuery $query) use (&$asked): SourcePage {
        $asked = $query;

        return new SourcePage([new Rate(['service' => 'Air', 'price' => 1])]);
    };
    $table = rates('table[search]=air&table[sort]=-margin,-service,days&table[filter][days]=3&table[filter][price]=1&table[page]=2&table[per_page]=3&table[layout]=board');

    expect($asked)->toEqual(new SourceQuery('air', ['service'], ['service' => SortDirection::Descending], ['days' => '3'], 2, 3))
        ->and($asked?->offset())->toBe(3)
        ->and(data_get($table, 'records'))->not->toHaveKey('total')
        ->and(data_get($table, 'records.next_page_url'))->toBeNull()
        ->and(data_get($table, 'resource.table.columns.*.name'))->not->toContain('margin');

    rates('table[per_page]=500&table[page]=-1&table[sort]=margin');
    expect($asked)->toEqual(new SourceQuery(null, ['service'], ['price' => SortDirection::Ascending, 'service' => SortDirection::Ascending], [], 1, 2));
});

it('tells a source the first and the last moment that a date filter asks for', function (mixed $value, ?string $from, ?string $until) {
    $period = new SourceQuery(null, [], [], ['taken_at' => $value], 1, 25)->period('taken_at');

    expect(array_map(fn (?DateTimeImmutable $at): ?string => $at?->format('Y-m-d H:i:s.u'), $period))->toBe([$from, $until]);
})->with([
    ['2026-01-01..2026-01-31', '2026-01-01 00:00:00.000000', '2026-01-31 23:59:59.999999'],
    ['2026-01-01T09:00..', '2026-01-01 09:00:00.000000', null],
    ['..2026-01-31', null, '2026-01-31 23:59:59.999999'],
    ['whenever', null, null],
    [['1'], null, null],
]);

it('sums up every row that a page holds', function () {
    RateSource::$answer = fn (): SourcePage => new SourcePage([new Rate(['service' => 'Air', 'price' => '0.10']), new Rate(['service' => 'Sea', 'price' => '0.20']), new Rate(['service' => 'Rail'])]);

    expect(rates('table[per_page]=3')['summaries'])->toEqual(['all' => ['price' => ['sum' => '0.30']]])
        ->and(data_get(rates(), 'records.next_page_url'))->not->toBeNull();
});

it('refuses a table that asks more than its source answers', function () {
    $refused = sourceProblems(fn (Columns $rate): Table => Table::make([
        TextColumn::make($rate->service)->searchableIndividually()->summarize(CustomSummary::make('first', DB::raw('min(service)'))),
        TextColumn::make($rate->days)->sortable()->visibleFor('nobody'),
        TextInputColumn::make($rate->price),
    ])->filters([SelectFilter::make($rate->margin)->options(['1' => 'One'])])->groups([Group::make($rate->days)]));

    expect($refused)->toContain('groups() order a query, which a source has none of.')
        ->toContain("a column writes its cells, and a source's rows can't change.")
        ->toContain('a CustomSummary is an aggregate of a query, which a source has none of.')
        ->toContain('sortable() lacks [days], which the table sorts by.')
        ->toContain('filterable() lacks [margin], which the table filters by.')
        ->toContain('asks for the ability [nobody], which no gate has');
    expect($refused)->not->toContain('has no column');
});
