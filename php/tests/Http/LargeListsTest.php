<?php

declare(strict_types=1);

use Halogen\Doctor\Checkup;
use Halogen\Doctor\Finding;
use Halogen\Doctor\OrderIndexes;
use Halogen\Doctor\TableInspection;
use Halogen\Eloquent\Columns;
use Halogen\Http\ListSearch;
use Halogen\Panels;
use Halogen\Schema\SearchMode;
use Halogen\Table\Board;
use Halogen\Table\Column;
use Halogen\Table\CustomSummary;
use Halogen\Table\Group;
use Halogen\Table\Nulls;
use Halogen\Table\ProgressColumn;
use Halogen\Table\Sort;
use Halogen\Table\Sum;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TextInputColumn;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\Fixtures\Workshop\Mechanic;
use Halogen\Tests\Fixtures\Workshop\MechanicResource;
use Halogen\Tests\Fixtures\Workshop\Repair;
use Halogen\Tests\Fixtures\Workshop\RepairResource;
use Halogen\Tests\MigratedTables;
use Halogen\Tests\WorkshopTestCase;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Events\QueryExecuted;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patch;

uses(WorkshopTestCase::class);

beforeEach(fn () => actingAs(user('editor')));

/** @return list<mixed> */
function titlesFound(string $query): array
{
    /** @var list<mixed> */
    return data_get(bench($query), 'records.data.*.title');
}

/** @return list<string> */
function statements(Closure $run): array
{
    DB::flushQueryLog();
    DB::enableQueryLog();
    $run();
    DB::disableQueryLog();

    return array_values(array_filter(array_column(DB::getQueryLog(), 'query'), fn (string $sql): bool => str_contains($sql, 'repairs')));
}

/** Seven repairs, from A to G. */
function seven(): void
{
    foreach (range('A', 'G') as $title) {
        repair(['title' => $title]);
    }
}

it('counts a list once for its pages, and reads the far ones from the end', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)->sortable()])->paginated([2])->defaultSort($repair->title));
    seven();
    $page = fn (string $query): mixed => Arr::only((array) bench($query)['records'], ['total', 'current_page', 'last_page', 'from', 'to']);

    expect($page('page=1&total=40'))->toEqual(['total' => 40, 'current_page' => 1, 'last_page' => 20, 'from' => 1, 'to' => 2])
        ->and($page('page=3&total=5'))->toMatchArray(['total' => 7, 'current_page' => 3])
        ->and($page('page=4&total=8'))->toMatchArray(['total' => 7, 'current_page' => 4, 'from' => 7, 'to' => 7])
        ->and($page('page=9'))->toMatchArray(['total' => 7, 'current_page' => 4])
        ->and($page('page=2&total=-3'))->toMatchArray(['total' => 7])
        ->and(titlesFound('page=3'))->toBe(['E', 'F'])
        ->and(titlesFound('page=4'))->toBe(['G'])
        ->and(titlesFound('page=3&sort=-title'))->toBe(['C', 'B'])
        ->and(implode(' ', statements(fn () => bench('page=1&total=40'))))->not->toContain('count(')
        ->and(array_filter(statements(fn () => bench('page=4')), fn (string $sql): bool => str_contains($sql, 'offset 6')))->toBe([]);
});

/** @param Closure(Columns<Mechanic>): Table $table */
function mechanics(Closure $table): void
{
    MechanicResource::$table = $table;
}

it('reads the far pages of a list in the order of a count', function () {
    mechanics(fn (Columns $mechanic): Table => Table::make([TextColumn::make($mechanic->name), TextColumn::count($mechanic->repairs)->sortable()])->paginated([2]));
    foreach (range(1, 5) as $count) {
        $mechanic = mechanic("M{$count}");
        array_map(fn () => repair(['mechanic_id' => $mechanic->id]), range(1, $count));
    }
    $names = fn (string $query): mixed => data_get(wire(propsOf(get("/workshop/mechanics?{$query}"), 'ResourcesIndexProps')), 'records.data.*.name');

    expect($names('sort=-repairs_count'))->toBe(['M5', 'M4'])
        ->and($names('sort=-repairs_count&page=2'))->toBe(['M3', 'M2'])
        ->and($names('sort=-repairs_count&page=3'))->toBe(['M1'])
        ->and($names('sort=repairs_count&page=3'))->toBe(['M5']);
});

/**
 * @param  Closure(Columns<Mechanic>): list<Column>  $columns
 * @param  list<string>  $sorts
 * @return array<string, list<string>>
 */
function mechanicsBy(Closure $columns, array $sorts): array
{
    mechanics(fn (Columns $mechanic): Table => Table::make([TextColumn::make($mechanic->name), ...$columns($mechanic)])->paginated([10]));

    return array_combine($sorts, array_map(function (string $sort): array {
        /** @var list<string> $names */
        $names = data_get(wire(propsOf(get("/workshop/mechanics?sort={$sort}"), 'ResourcesIndexProps')), 'records.data.*.name');

        return $names;
    }, $sorts));
}

it('sorts a list by a total of related records', function () {
    foreach (['Ann' => [[30, 'b'], [10, 'd']], 'Bob' => [[25, 'C']], 'Cyn' => [], 'Dee' => [[5, 'a'], [5, 'e'], [5, 'f']]] as $name => $repairs) {
        $mechanic = mechanic($name);
        foreach ($repairs as [$minutes, $title]) {
            repair(['mechanic_id' => $mechanic->id, 'minutes' => $minutes, 'title' => $title]);
        }
    }

    expect(mechanicsBy(fn (Columns $mechanic): array => [
        TextColumn::sum($mechanic->repairs->minutes)->sortable(),
        TextColumn::avg($mechanic->repairs->minutes)->sortable(),
        TextColumn::min($mechanic->repairs->title)->sortable(),
        ProgressColumn::sum($mechanic->repairs->position)->maxValue(100)->sortable(),
    ], ['repairs_sum_minutes', '-repairs_sum_minutes', 'repairs_avg_minutes', '-repairs_avg_minutes', 'repairs_min_title', '-repairs_min_title']))->toBe([
        'repairs_sum_minutes' => ['Cyn', 'Dee', 'Bob', 'Ann'],
        '-repairs_sum_minutes' => ['Ann', 'Bob', 'Dee', 'Cyn'],
        'repairs_avg_minutes' => ['Dee', 'Ann', 'Bob', 'Cyn'],
        '-repairs_avg_minutes' => ['Bob', 'Ann', 'Dee', 'Cyn'],
        'repairs_min_title' => ['Dee', 'Ann', 'Bob', 'Cyn'],
        '-repairs_min_title' => ['Bob', 'Ann', 'Dee', 'Cyn'],
    ])->and(mechanicsBy(fn (Columns $mechanic): array => [TextColumn::max($mechanic->repairs->minutes)->sortable()->sortNulls(Nulls::First)], ['repairs_max_minutes', '-repairs_max_minutes']))->toBe([
        'repairs_max_minutes' => ['Cyn', 'Dee', 'Bob', 'Ann'],
        '-repairs_max_minutes' => ['Cyn', 'Ann', 'Bob', 'Dee'],
    ]);
});

it('opens a list in the order of a total', function () {
    mechanics(fn (Columns $mechanic): Table => Table::make([TextColumn::make($mechanic->name), TextColumn::sum($mechanic->repairs->minutes)])->defaultSortBy([Sort::sum($mechanic->repairs->minutes)]));
    foreach (['Ann' => 5, 'Bob' => 20] as $name => $minutes) {
        repair(['mechanic_id' => mechanic($name)->id, 'minutes' => $minutes]);
    }

    expect(data_get(wire(propsOf(get('/workshop/mechanics'), 'ResourcesIndexProps')), 'records.data.*.name'))->toBe(['Bob', 'Ann']);
});

/** @param Columns<Mechanic> $mechanic */
function repairCounts(Columns $mechanic): Table
{
    return Table::make([TextColumn::make($mechanic->name)->sortable(), TextColumn::count($mechanic->repairs)->sortable()])->paginated([2]);
}

it('reads each page of a query of the host\'s own as it stands', function (Closure $scope, array $names) {
    mechanics(fn (Columns $mechanic): Table => repairCounts($mechanic)->defaultSort($mechanic->name));
    foreach (range(1, 5) as $count) {
        $mechanic = mechanic("M{$count}");
        array_map(fn () => repair(['mechanic_id' => $mechanic->id]), range(1, $count));
    }
    $scopes = Mechanic::getAllGlobalScopes();
    try {
        Mechanic::addGlobalScope('host', $scope);

        expect(data_get(wire(propsOf(get('/workshop/mechanics?page=2'), 'ResourcesIndexProps')), 'records.data.*.name'))->toBe($names);
    } finally {
        Mechanic::setAllGlobalScopes($scopes);
    }
})->with([
    'a row for each related record' => [fn (Builder $query) => $query->join('repairs', 'repairs.mechanic_id', '=', 'mechanics.id')->select('mechanics.*'), ['M2', 'M3']],
    'an order by a count' => [fn (Builder $query) => $query->orderByDesc('repairs_count'), ['M3', 'M4']],
]);

it('shows no record that left the list as its page was read', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)->searchable()])->defaultSort($repair->id)->paginated([2]));
    array_map(fn (string $name) => repair(['title' => "Kettle {$name}"]), range('A', 'G'));
    $isLeaving = true;
    DB::listen(function (QueryExecuted $query) use (&$isLeaving): void {
        if ($isLeaving && str_contains($query->sql, 'offset')) {
            $isLeaving = false;
            Repair::query()->where('title', 'Kettle C')->update(['title' => 'Gone']);
        }
    });

    expect(titlesFound('search=kettle&page=2'))->toBe(['Kettle D', 'Kettle E']);
});

it('counts the related records of the page\'s rows alone', function () {
    mechanics(fn (Columns $mechanic): Table => repairCounts($mechanic)->defaultSort($mechanic->name));
    foreach (range(1, 7) as $count) {
        $mechanic = mechanic("M{$count}");
        array_map(fn () => repair(['mechanic_id' => $mechanic->id]), range(1, $count));
    }
    $page = function (string $query): array {
        $list = [];
        $statements = statements(function () use ($query, &$list): void {
            $list = wire(propsOf(get("/workshop/mechanics?{$query}"), 'ResourcesIndexProps'));
        });

        return [data_get($list, 'records.data.*.repairs_count'), count(array_filter($statements, fn (string $sql): bool => str_contains($sql, 'offset')))];
    };

    expect($page('page=2'))->toBe([[3, 4], 0])
        ->and($page('page=3'))->toBe([[5, 6], 0])
        ->and($page('page=4'))->toBe([[7], 0])
        ->and($page('sort=-repairs_count&page=2'))->toBe([[5, 4], 1]);

    // An order of the host's own may read the count.
    mechanics(fn (Columns $mechanic): Table => repairCounts($mechanic)->defaultSortBy([Sort::using('busiest', fn (Builder $query) => $query->orderByDesc('repairs_count'))]));
    expect($page('page=2'))->toBe([[5, 4], 1]);
});

it('counts no further than the limit', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)->searchable()])->paginated([2])->defaultSort($repair->title)->countLimit(3)->board(Board::enum($repair->stage)->nullable()));
    seven();

    expect(data_get(bench(), 'resource.table.countLimit'))->toBe(3)
        ->and(data_get(bench(), 'records.total'))->toBe(4)
        ->and(data_get(bench('page=3'), 'records.total'))->toBe(7)
        ->and(titlesFound('page=3'))->toBe(['E', 'F'])
        ->and(data_get(bench('page=4'), 'records.total'))->toBe(7)
        ->and(data_get(bench('page=2&total=4'), 'records.next_page_url'))->not->toBeNull()
        ->and(data_get(bench('search=A&page=5'), 'records'))->toMatchArray(['total' => 1, 'current_page' => 1])
        ->and(data_get(bench('layout=board'), 'boardColumns.0.total'))->toBe(4);
});

it('scrolls through a list, and reads again the row that a cell wrote', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)->searchable(), TextInputColumn::make($repair->minutes)])->paginated([3])->defaultSort($repair->title)->infiniteScroll());
    seven();
    $page = get('/workshop/repairs?row=2')->assertOk();
    $list = wire($page->inertiaProps());
    $next = data_get($list, 'records.next_cursor');
    assert(is_string($next));

    expect(data_get($list, 'resource.table.infiniteScroll'))->toBeTrue()
        ->and(data_get($list, 'records.data.*.title'))->toBe(['A', 'B', 'C'])
        ->and(get('/workshop/repairs', ['X-Inertia' => 'true', 'X-Inertia-Version' => version('workshop')])->json('scrollProps.records'))->toMatchArray(['pageName' => 'cursor', 'previousPage' => null, 'currentPage' => 1, 'reset' => false]);
    $second = again('cursor='.urlencode($next), 'records,can');
    expect(data_get($second, 'props.records.data.*.title'))->toBe(['D', 'E', 'F'])
        ->and(data_get($second, 'mergeProps'))->toContain('can')
        ->and(data_get($second, 'matchPropsOn'))->toContain('records.data.id');

    $row = again('row=7&search=nothing', 'records,recordVersions');
    expect(data_get($row, 'props.records.data.*.title'))->toBe(['G'])
        ->and(data_get($row, 'props.records.next_cursor'))->toBeNull()
        ->and(array_keys((array) data_get($row, 'props.recordVersions')))->toBe([7])
        ->and(data_get(again('row=99', 'records'), 'props.records.data'))->toBe([]);
    patch('/workshop/repairs/7/columns/minutes', ['value' => 5], ['referer' => 'http://localhost/workshop/repairs'])->assertRedirect('/workshop/repairs?row=7');
});

it('loads the values of a slow column once the list shows', function () {
    $calls = 0;
    repairs(function (Columns $repair) use (&$calls): Table {
        return Table::make([
            TextColumn::make($repair->title),
            TextColumn::computed('reach', fn (Repair $repair): string => "Reach of {$repair->title}")->lazy(),
            TextColumn::loaded('views', function (Collection $repairs) use (&$calls): array {
                /** @var Collection<int, Repair> $repairs */
                $calls++;

                return $repairs->mapWithKeys(fn (Repair $repair): array => $repair->id === 2 ? [] : [$repair->id => strlen($repair->title)])->all();
            }),
            TextColumn::computed('secret', fn (Repair $repair): string => 'No')->lazy()->visibleFor('seeCode'),
        ])->paginated([2])->defaultSort($repair->id);
    });
    foreach (['Kettle', 'Lamp', 'Radio'] as $title) {
        repair(['title' => $title]);
    }

    $list = bench();
    expect(data_get($list, 'resource.table.columns.*.lazy'))->toBe([null, true, true])
        ->and($list)->not->toHaveKey('lazyStates')
        ->and(data_get($list, 'records.data.0'))->not->toHaveKeys(['reach', 'views'])
        ->and($calls)->toBe(0);
    $states = again('', 'lazyStates');
    expect(data_get($states, 'props.lazyStates'))->toEqual([1 => ['reach' => 'Reach of Kettle', 'views' => 6], 2 => ['reach' => 'Reach of Lamp', 'views' => null]])
        ->and(data_get($states, 'mergeProps'))->toContain('lazyStates')
        ->and($calls)->toBe(1)
        ->and(data_get(again('lazy[]=3&lazy[]=99&lazy[]=x', 'lazyStates'), 'props.lazyStates'))->toEqual([3 => ['reach' => 'Reach of Radio', 'views' => 5]]);
});

/** What the migration of a trigram index creates. */
function withTrigrams(): void
{
    if (DB::getDriverName() === 'pgsql') {
        DB::statement("create or replace function immutable_unaccent(text) returns text language sql immutable as \$\$ select public.unaccent('public.unaccent', \$1) \$\$");
    }
}

it('searches by words that an index finds', function (SearchMode $mode) {
    withTrigrams();
    if ($mode === SearchMode::FullText && DB::getDriverName() !== 'sqlite') {
        MigratedTables::$paths = [];
        Schema::table('repairs', fn (Blueprint $table) => $table->fullText('title'));
    }
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)->searchable()->sortable(), TextColumn::relationship($repair->mechanic->name)->searchable(), TextColumn::make($repair->minutes)->searchable()])
        ->searchMode($mode)->defaultSort($repair->id));
    repair(['title' => 'A kettle lamp', 'minutes' => 41]);
    repair(['title' => 'The old kettle', 'mechanic_id' => mechanic('Ada')->id]);
    repair(['title' => 'Radio']);
    repair(['title' => 'Ấm nước thế kỷ']);

    expect(titlesFound('search=kettle+lamp'))->toBe(['A kettle lamp'])
        ->and(titlesFound('search=%22old+kettle%22'))->toBe(['The old kettle'])
        ->and(titlesFound('search=kettle+ada'))->toBe(['The old kettle'])
        ->and(titlesFound('search=kettle+41'))->toBe(['A kettle lamp'])
        ->and(titlesFound('search=kettle+radio'))->toBe([])
        ->and(titlesFound('search=the+kettle+ada'))->toBe(['The old kettle'])
        ->and(titlesFound('search=%2Bradio*'))->toHaveCount(DB::getDriverName() === 'sqlite' || $mode === SearchMode::Trigram ? 0 : 1)
        ->and(titlesFound("search='%22%3E%3C()~-"))->toBe([])
        ->and(titlesFound('search='.rawurlencode('nước thế')))->toBe(['Ấm nước thế kỷ'])
        ->and(titlesFound('search='.rawurlencode("nu\u{031B}o\u{031B}\u{0301}c the\u{0302}\u{0301}")))->toBe(['Ấm nước thế kỷ'])
        ->and(titlesFound('search=kettle&sort=-title'))->toBe(['The old kettle', 'A kettle lamp']);
})->with([SearchMode::Trigram, SearchMode::FullText]);

it('looks in each table of a search on its own', function (SearchMode $mode) {
    if (! in_array(DB::getDriverName(), $mode === SearchMode::Trigram ? ['pgsql'] : ['pgsql', 'mysql', 'mariadb'], true)) {
        WorkshopTestCase::markTestSkipped('The database has no index for the mode.');
    }
    withTrigrams();
    if ($mode === SearchMode::FullText) {
        MigratedTables::$paths = [];
        Schema::table('repairs', fn (Blueprint $table) => $table->fullText('title'));
    }
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)->searchable(), TextColumn::relationship($repair->mechanic->name)->searchable()])
        ->searchable([$repair->id])->searchMode($mode)->defaultSort($repair->id));
    $ada = mechanic('Ada')->id;
    repair(['title' => 'Kettle', 'mechanic_id' => $ada]);
    repair(['title' => 'Ada lamp']);
    repair(['title' => 'Radio', 'mechanic_id' => $ada]);
    $found = [];
    $statements = implode(' ', statements(function () use (&$found): void {
        $found = titlesFound('search=ada');
    }));

    expect($found)->toHaveCount(3)
        ->and(titlesFound('search=ada+kettle'))->toBe(['Kettle'])
        ->and(titlesFound('search=ada+3'))->toBe(['Radio'])
        ->and(titlesFound('search=3'))->toBe(['Radio'])
        ->and($statements)->toContain('union')
        // No key holds a letter.
        ->and($statements)->not->toContain('id" as text')
        ->and($statements)->not->toContain('id` using')
        ->and($statements)->not->toContain('or exists');
})->with([SearchMode::Trigram, SearchMode::FullText]);

it('searches a select\'s records through the indexes of their table', function () {
    withTrigrams();
    mechanic('Ấda');
    mechanic('Grace');
    $search = function (): string {
        DB::flushQueryLog();
        DB::enableQueryLog();
        getJson('/workshop/repairs/fields/mechanic_id/options?search=ada')->assertOk()->assertJsonCount(1);

        return implode(' ', array_column(DB::getQueryLog(), 'query'));
    };
    expect($search())->not->toContain('immutable_unaccent');

    mechanics(fn (Columns $mechanic): Table => Table::make([TextColumn::make($mechanic->name)->searchable()])->searchMode(SearchMode::Trigram));
    expect($search())->toContain('immutable_unaccent("mechanics"."name") ilike');
})->skip(fn (): bool => DB::getDriverName() !== 'pgsql', 'Only PostgreSQL has a trigram index.');

it('names the extension that a search needs and the database lacks', function () {
    $lacking = fn (): array => array_values(array_filter(
        array_merge(...array_column(app(Checkup::class)->reports()['panels'], 'findings')),
        fn (Finding $finding): bool => str_contains($finding->text, '`unaccent`'),
    ));
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)->searchable()]));
    mechanics(fn (Columns $mechanic): Table => Table::make([TextColumn::make($mechanic->name)->searchable()->withoutSearchFolding()]));
    expect($lacking())->toBe([]);

    DB::beginTransaction();
    DB::statement('create schema extensions');
    DB::statement('alter extension unaccent set schema extensions');
    $elsewhere = $lacking();
    DB::statement('drop extension unaccent');
    $missing = $lacking();
    $blockers = app(Checkup::class)->blockers(app(Panels::class)->get('workshop'));
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)->searchable()->withoutSearchFolding()]));
    $exact = $lacking();
    DB::rollBack();

    expect($elsewhere)->toHaveCount(1)
        ->and($missing)->toHaveCount(1)
        ->and($missing[0]->text)->toStartWith("The search of the [repairs] list needs PostgreSQL's `unaccent` extension")
        ->and($missing[0]->isBlocker)->toBeFalse()
        ->and($blockers)->toBe([])
        ->and($exact)->toBe([]);
})->skip(fn (): bool => DB::getDriverName() !== 'pgsql', 'Only PostgreSQL has the extension.');

it('searches a column that no trigram index covers as text', function () {
    $repair = new Columns(Repair::class);
    $table = Table::make([TextColumn::make($repair->title)->searchable()])->searchMode(SearchMode::Trigram);
    $query = fn (Model $model): Builder => $model->newQuery();
    $found = ListSearch::within(new RepairResource, $query(new Repair), [$repair->title, $repair->mechanic_id], ['ada'], ListSearch::inTrigrams($table));

    expect($found->toSql())->toContain('immutable_unaccent("repairs"."title")')
        ->and($found->toSql())->not->toContain('immutable_unaccent("repairs"."mechanic_id")');
})->skip(fn (): bool => DB::getDriverName() !== 'pgsql', 'Only PostgreSQL has a trigram index.');

it('advises the index that the database reads for an order with empty values', function () {
    MigratedTables::$paths = [];
    $digits = '(select 0 as n'.implode(array_map(fn (int $digit): string => " union all select {$digit}", range(1, 9))).')';
    DB::insert('insert into repairs (title) select \'Kettle\' from '.implode(', ', array_map(fn (string $name): string => "{$digits} as {$name}", range('a', 'e'))));
    $advice = function (string $index): array {
        Schema::table('repairs', fn (Blueprint $table) => $table->rawIndex($index, 'by_'.hash('crc32b', $index)));

        return array_values(array_filter((new TableInspection(new RepairResource, null))->growth(), fn (string $text): bool => str_contains($text, 'default order')));
    };
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->defaultSortBy([Sort::ascending($repair->position), Sort::descending($repair->due_at)]));
    $index = DB::getDriverName() === 'pgsql' ? 'position, (due_at is null), due_at desc, id desc' : 'position, due_at desc, id desc';

    expect($advice('position, due_at, id'))->toBe(["[repairs] holds 100,000 rows or more with no index in the list's default order, so each page sorts the rows it matches: index ({$index})."])
        ->and($advice($index))->toBe([]);

    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)]));
    expect($advice('code'))->toBe([]);
});

it('advises the index of the order that SQLite compares', function () {
    MigratedTables::$paths = [];
    $holds = function (string $index, array $order, bool $isIncrementing = true): bool {
        DB::statement('drop index if exists by_order');
        DB::statement("create index by_order on repairs ({$index})");
        $model = new Repair;
        $model->setIncrementing($isIncrementing);

        /** @var list<string> $order */
        return OrderIndexes::of($model)->hold(null, $order);
    };

    expect($holds('(due_at is null), due_at', ['(due_at is null)', 'due_at', 'id']))->toBeTrue()
        ->and($holds('(created_at is null), due_at', ['(due_at is null)', 'due_at', 'id']))->toBeFalse()
        ->and($holds('position, coalesce(due_at, ends_at) desc', ['position', 'coalesce(due_at, ends_at) desc']))->toBeTrue()
        ->and($holds('position', ['position', 'id']))->toBeTrue()
        // The rows' own number ends the index, and a UUID is none.
        ->and($holds('position', ['position', 'id'], isIncrementing: false))->toBeFalse()
        ->and($holds('title', ['title collate nocase', 'id']))->toBeFalse()
        ->and($holds('title collate nocase', ['title collate nocase', 'id']))->toBeTrue();
})->skip(fn (): bool => DB::getDriverName() !== 'sqlite', 'The others compare text by the column.');

it('puts what a full-text search finds best first, until the user sorts', function () {
    if (DB::getDriverName() === 'sqlite') {
        repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)->searchable()])->searchMode(SearchMode::FullText)->defaultSort($repair->title));
        repair(['title' => 'Lamp']);
        expect(data_get(bench('search=lamp'), 'query.sort'))->toHaveCount(1);

        return;
    }
    MigratedTables::$paths = [];
    Schema::table('repairs', fn (Blueprint $table) => $table->fullText('title'));
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)->searchable()->sortable(), TextColumn::relationship($repair->mechanic->name)->searchable()])
        ->searchMode(SearchMode::FullText)->defaultSort($repair->title, SortDirection::Descending));
    foreach (['Kettle and the radio', 'Lamp lamp lamp', 'A lamp', 'Radio'] as $title) {
        repair(['title' => $title]);
    }
    foreach (['Clock', 'Watch', 'Bell'] as $title) {
        repair(['title' => $title, 'mechanic_id' => mechanic('Ada')->id]);
    }

    expect(titlesFound('search=lamp'))->toBe(['Lamp lamp lamp', 'A lamp'])
        ->and(titlesFound('search=ada'))->toBe(['Watch', 'Clock', 'Bell'])
        ->and(data_get(bench('search=lamp'), 'query'))->not->toHaveKey('sort.0')
        ->and(titlesFound('search=lamp&sort=title'))->toBe(['A lamp', 'Lamp lamp lamp'])
        ->and(titlesFound('search=the+radio'))->toHaveCount(2);
});

it('finds a word of the full text by its start, and a phrase by whole words', function () {
    MigratedTables::$paths = [];
    Schema::table('repairs', fn (Blueprint $table) => $table->fullText('title'));
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)->searchable()])->searchMode(SearchMode::FullText)->defaultSort($repair->id));
    foreach (['Headphones, crackling', 'A head lamp', 'The forehead strap', "A clock's hand"] as $title) {
        repair(['title' => $title]);
    }

    expect(titlesFound('search=headph'))->toBe(['Headphones, crackling'])
        ->and(titlesFound('search=head'))->toEqualCanonicalizing(['Headphones, crackling', 'A head lamp'])
        ->and(titlesFound('search=head+lam'))->toBe(['A head lamp'])
        ->and(titlesFound('search='.rawurlencode('"head lam"')))->toBe([])
        ->and(titlesFound('search='.rawurlencode('"head lamp"')))->toBe(['A head lamp']);
    // PostgreSQL's query is a syntax of its own, which the search can't break.
    if (DB::getDriverName() === 'pgsql') {
        expect(titlesFound('search='.rawurlencode("clock's")))->toBe(["A clock's hand"])
            ->and(titlesFound('search='.rawurlencode("' | !\\ :* &")))->toBe([]);
    }
})->skip(fn (): bool => DB::getDriverName() === 'sqlite', 'A full-text search looks in the text there.');

it('asks a search engine for keys, and keeps to what the user reaches', function () {
    $asked = [];
    repairs(function (Columns $repair) use (&$asked): Table {
        return Table::make([TextColumn::make($repair->title)->searchable(), TextColumn::make($repair->code)->searchable()->visibleFor('seeCode')])->defaultSort($repair->id)
            ->searchEngine(function (string $search, int $limit) use (&$asked): array {
                $asked[] = [$search, $limit];

                return $search === 'many' ? range(1, $limit) : [2, 99, 'x', 3];
            });
    });
    seven();

    switchTo(user('admin', 'admin@example.com'));
    expect(titlesFound('search=anything'))->toBe(['B', 'C'])
        ->and($asked)->toBe([['anything', 1001]])
        ->and(titlesFound('search='.rawurlencode("Pho\u{031B}\u{0309}")))->toBe(['B', 'C'])
        ->and($asked[1])->toBe(['Phở', 1001])
        ->and(bench('search=anything')['searchCapped'])->toBeFalse()
        ->and(bench('search=many')['searchCapped'])->toBeTrue();

    // The engine indexes a column that an editor doesn't see.
    $asked = [];
    switchTo(user('editor', 'other@example.com'));
    expect(titlesFound('search=d'))->toBe(['D'])
        ->and($asked)->toBe([]);
});

it('asks the engine of each list that a request builds', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)->searchable()])->searchEngine(fn (string $search, int $limit): array => [1]));
    mechanics(fn (Columns $mechanic): Table => Table::make([TextColumn::make($mechanic->name)->searchable()])->searchEngine(fn (string $search, int $limit): array => [2]));
    foreach (['A', 'B'] as $name) {
        repair(['title' => $name]);
        mechanic($name);
    }
    $headers = ['X-Inertia' => 'true', 'X-Inertia-Version' => version('workshop'), 'X-Inertia-Partial-Component' => 'Halogen/Dashboard', 'X-Inertia-Partial-Data' => 'widget:repair-table,widget:mechanic-table'];
    $props = get('/workshop/overview?repair-table[search]=x&mechanic-table[search]=x', $headers)->assertOk()->json('props');

    expect(data_get($props, 'widget:repair-table.records.data.*.title'))->toBe(['A'])
        ->and(data_get($props, 'widget:mechanic-table.records.data.*.name'))->toBe(['B']);
});

it('searches as the host does', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)->searchable()])->defaultSort($repair->id)
        ->searchUsing(fn (Builder $query, string $search, User $user) => $query->where('title', $search)->orWhere('title', $user->name === 'Ada Lovelace' ? 'G' : 'A')));
    seven();
    expect(titlesFound('search=B'))->toBe(['B', 'G']);

    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)->searchable()])->searchable([$repair->code])->searchUsing(fn (Builder $query, string $search) => $query->where('title', 'G')));
    expect(titlesFound('search=B'))->toBe(['B']);
});

it('leaves the sort and the search of a short table to the browser', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)->sortable()->searchableIndividually(), TextColumn::make($repair->minutes)->summarize(Sum::make())])->clientSide());
    seven();
    $list = bench();

    expect(data_get($list, 'resource.table'))->toMatchArray(['clientSide' => true, 'withoutPagination' => true])
        ->and(data_get($list, 'records.data'))->toHaveCount(7)
        ->and($list['allSummaries'])->toBeNull()
        ->and($list['pageSummaries'])->toBeNull();

    $searched = bench('search=B&search_columns[title]=B');
    expect(data_get($searched, 'records.data'))->toHaveCount(7)
        ->and(data_get($searched, 'query'))->toMatchArray(['search' => 'B', 'searchColumns' => ['title' => 'B']]);
});

it('refuses what a large or a short list can\'t do', function () {
    expect(tableProblems(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)->searchable()->lazy()])->infiniteScroll()->lazyLoaded()->countLimit(0)->searchMode(SearchMode::FullText)))->toHaveCount(3)
        ->and(tableProblems(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->minutes)->searchable()])->searchMode(SearchMode::FullText)->searchLanguage("english', x")))->toHaveCount(2)
        ->and(tableProblems(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->searchMode(SearchMode::Engine)->searchLanguage('simple')))->toHaveCount(2)
        ->and(tableProblems(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->searchEngine(fn (string $search, int $limit): array => [])->searchUsing(fn (Builder $query, string $search) => $query)))->toHaveCount(2)
        ->and(tableProblems(fn (Columns $repair): Table => Table::make([
            TextColumn::make($repair->title)->summarize(CustomSummary::make('first', DB::raw('min(title)'))),
            TextColumn::computed('length', fn (Repair $repair): int => 1)->sortableBy($repair->title),
            TextColumn::relationship($repair->mechanic->name)->searchable(),
        ])->clientSide()->maxSelectableRecords(2000)->groups([Group::make($repair->paid)])->searchMode(SearchMode::Trigram)))->toHaveCount(6);
    if (DB::getDriverName() === 'pgsql') {
        expect(tableProblems(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->notes)->searchable()])->searchMode(SearchMode::FullText)))->toHaveCount(1)
            ->and(tableProblems(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->notes)->searchable()])->searchMode(SearchMode::FullText)->searchVector($repair->title)))->toBe([]);
    }
});

it('wants a limit on a text field over a column that has one', function () {
    Schema::dropColumns('repairs', ['code', 'title']);
    Schema::table('repairs', function (Blueprint $table) {
        $table->rawColumn('code', 'varchar(40)')->nullable();
        $table->rawColumn('title', 'varchar(20)')->nullable();
    });
    $limits = array_filter((new TableInspection(new RepairResource, null))->findings(), fn (Finding $finding): bool => str_contains($finding->text, 'holds'));

    // The title's field has a `maxLength()`.
    expect(array_column($limits, 'text'))->toBe(['[repairs.code] holds 40 characters, but its field has no `maxLength()`, so a save with a longer text fails.']);
});
