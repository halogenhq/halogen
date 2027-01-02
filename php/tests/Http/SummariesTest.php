<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Table\Average;
use Halogen\Table\Board;
use Halogen\Table\Count;
use Halogen\Table\CustomSummary;
use Halogen\Table\Group;
use Halogen\Table\IconColumn;
use Halogen\Table\ProgressColumn;
use Halogen\Table\Range;
use Halogen\Table\Sum;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Halogen\Table\TextInputColumn;
use Halogen\Tests\Fixtures\Workshop\Stage;
use Halogen\Tests\WorkshopTestCase;
use Illuminate\Support\Facades\DB;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;

uses(WorkshopTestCase::class);

beforeEach(fn () => actingAs(user('editor')));

/** What the records that the list keeps come to, which the page asks for after it shows. */
function footer(string $query = ''): mixed
{
    $headers = ['X-Inertia' => 'true', 'X-Inertia-Version' => version('workshop'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => 'allSummaries'];

    return get("/workshop/repairs?{$query}", $headers)->assertOk()->json('props.allSummaries');
}

it('sums up the numbers of inputs and bars', function () {
    repairs(fn (Columns $repair): Table => Table::make([
        TextInputColumn::make($repair->fee)->summarize(Sum::make()),
        ProgressColumn::make($repair->minutes)->maxValue(60)->summarize(Average::make()),
    ]));
    repair(['fee' => '10.10', 'minutes' => 3]);
    repair(['fee' => '0.05', 'minutes' => 4]);

    expect(footer())->toEqual(['fee' => ['sum' => '10.15'], 'minutes' => ['average' => 3.5]]);
});

it('sums up what the list keeps, and its page beside it', function () {
    repairs(fn (Columns $repair): Table => Table::make([
        TextColumn::make($repair->title)->searchable()->summarize(Count::make(), Range::make()),
        TextColumn::make($repair->fee)->summarize(Sum::make(), Average::make(), Range::make()),
        TextColumn::make($repair->minutes)->summarize(Sum::make(), Average::make()),
        TextColumn::make($repair->due_at)->summarize(Range::make()),
    ])->paginated([2])->defaultSort($repair->id)->filters([TernaryFilter::make($repair->paid)]));
    repair(['title' => 'Kettle', 'fee' => '10.10', 'minutes' => 3, 'due_at' => '2031-03-04 17:30:00']);
    repair(['title' => 'Lamp', 'fee' => '0.05', 'minutes' => 4]);
    repair(['title' => 'Radio', 'fee' => '0', 'minutes' => null, 'paid' => true, 'due_at' => '2031-03-06 08:00:00']);

    $list = bench();
    expect($list['pageSummaries'])->toEqual([
        'title' => ['count' => 2, 'range' => ['max' => 'Lamp', 'min' => 'Kettle']],
        'fee' => ['average' => '5.08', 'range' => ['max' => '10.10', 'min' => '0.05'], 'sum' => '10.15'],
        'minutes' => ['average' => 3.5, 'sum' => 7],
        'due_at' => ['range' => ['max' => '2031-03-04T17:30:00.000000Z', 'min' => '2031-03-04T17:30:00.000000Z']],
    ])->and($list)->not->toHaveKey('allSummaries')
        ->and(data_get(footer(), 'title.count'))->toBe(3)
        ->and(data_get(footer(), 'due_at.range.max'))->toBe('2031-03-06T08:00:00.000000Z')
        ->and(footer('filter[paid]=true'))->toEqual([
            'title' => ['count' => 1, 'range' => ['max' => 'Radio', 'min' => 'Radio']],
            'fee' => ['average' => '0.00', 'range' => ['max' => '0.00', 'min' => '0.00'], 'sum' => '0.00'],
            'minutes' => ['average' => null, 'sum' => 0],
            'due_at' => ['range' => ['max' => '2031-03-06T08:00:00.000000Z', 'min' => '2031-03-06T08:00:00.000000Z']],
        ])
        ->and(data_get(footer('search=nothing'), 'fee'))->toEqual(['average' => null, 'range' => ['max' => null, 'min' => null], 'sum' => '0.00'])
        ->and(bench('filter[paid]=true')['pageSummaries'])->toBeNull();
});

it('sums up each group over all its records, those of other pages too', function (string $by, array $keys) {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title), TextColumn::make($repair->minutes)->summarize(Sum::make())])->paginated([5])
        ->groups([Group::enum($repair->stage), Group::date($repair->due_at), Group::make($repair->paid), Group::relationship($repair->mechanic->name)]));
    [$ada, $ghost] = [mechanic('Ada'), mechanic('Ghost')];
    foreach ([[Stage::Waiting, $ada, '04 16:59:00', true], [Stage::Waiting, $ada, '04 16:00:00', true], [Stage::Done, $ada, '04 17:30:00', false], [null, $ghost, null, false], [null, null, null, false], [null, null, null, false]] as $at => [$stage, $mechanic, $due, $isPaid]) {
        repair(['title' => 'Kettle', 'minutes' => 10 ** $at, 'stage' => $stage, 'mechanic_id' => $mechanic?->id, 'due_at' => $due === null ? null : "2031-03-{$due}", 'paid' => $isPaid]);
    }

    /** @var list<array{key: string|null, summaries: array{minutes: array{sum: int}}}> $groups */
    $groups = bench("group={$by}")['groups'];
    expect(array_map(fn (array $group): array => [$group['key'], $group['summaries']['minutes']['sum']], $groups))->toEqual($keys);
})->with([
    'an enum' => ['stage', [['waiting', 11], ['done', 100], [null, 111000]]],
    'a day in the zone of the panel' => ['due_at', [['2031-03-04', 11], ['2031-03-05', 100], [null, 111000]]],
    'a boolean' => ['paid', [['false', 111100], ['true', 11]]],
    'a related record' => ['mechanic__name', [['1', 111], ['2', 1000], [null, 110000]]],
]);

it('sums up two texts that differ in their case alone by the comparison of the engine', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->notes)->summarize(Count::make())])->groups([Group::make($repair->notes)])->defaultGroup($repair->notes));
    foreach (['a', 'A', 'a'] as $notes) {
        repair(['notes' => $notes]);
    }

    $merges = in_array(DB::getDriverName(), ['mysql', 'mariadb'], true);
    expect(collect((array) bench()['groups'])->pluck('summaries.notes.count', 'key')->all())->toEqual($merges ? ['A' => 3, 'a' => 3] : ['A' => 1, 'a' => 2]);
});

it("counts the records of each icon, and reads the host's own aggregates", function () {
    repairs(fn (Columns $repair): Table => Table::make([
        IconColumn::boolean($repair->paid)->summarize(Count::make()->icons()),
        TextColumn::make($repair->title)->summarize(CustomSummary::make('first', DB::raw('min(title)'))->plain(), CustomSummary::make('titles', DB::raw('count(distinct title)'))->label('Kinds')),
        TextColumn::make($repair->fee)->summarize(CustomSummary::make('unpaid', DB::raw("sum(case when stage = 'done' then fee end)"))),
        TextColumn::make($repair->due_at)->summarize(CustomSummary::make('next_due', DB::raw('min(due_at)'))),
    ])->tabs([Tab::make('all'), Tab::make('waiting')->filter($repair->stage, Stage::Waiting)])->board(Board::enum($repair->stage)->only(Stage::Waiting)));
    repair(['paid' => true, 'title' => '7', 'stage' => Stage::Waiting, 'due_at' => '2031-03-04 17:30:00']);
    repair(['title' => 'Lamp', 'stage' => Stage::Done, 'fee' => '2.50']);
    repair(['title' => 'Lamp']);

    expect(footer())->toEqual([
        'paid' => ['count' => 3, 'icons' => [['count' => 1, 'value' => true], ['count' => 2, 'value' => false]]],
        'title' => ['custom' => ['first' => '7', 'titles' => 2]],
        'fee' => ['custom' => ['unpaid' => DB::getDriverName() === 'sqlite' ? 2.5 : '2.50']],
        'due_at' => ['custom' => ['next_due' => '2031-03-04T17:30:00.000000Z']],
    ])->and(data_get(footer('tab=waiting'), 'title.custom'))->toBe(['first' => '7', 'titles' => 1])
        ->and(data_get(footer('layout=board'), 'paid.count'))->toBe(1);
});

it('leaves out what sums up a column that the user may not see', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title), TextColumn::make($repair->code)->visibleFor('seeCode')->summarize(Range::make())])->paginated([1])->groups([Group::enum($repair->stage)])->defaultGroup($repair->stage));
    repair(['code' => 'K-9']);
    repair(['code' => 'K-1']);

    expect(footer())->toBeNull()->and(bench())->toMatchArray(['pageSummaries' => null])
        ->and(data_get(bench(), 'groups.0'))->not->toHaveKey('summaries');
    switchTo(user('admin', 'admin@example.com'));
    expect(footer())->toBe(['code' => ['range' => ['max' => 'K-9', 'min' => 'K-1']]]);
});

it('names the summaries that make no sense', function () {
    expect(tableProblems(fn (Columns $repair): Table => Table::make([
        TextColumn::make($repair->title)->summarize(Sum::make(), CustomSummary::make('Two words', DB::raw('1'))),
        TextColumn::make($repair->paid)->summarize(Range::make()),
        TextColumn::make($repair->notes)->summarize(Count::make(), Count::make()),
        TextColumn::make($repair->minutes)->summarize(Count::make()->icons()->locale('no locale')),
        IconColumn::make($repair->position)->summarize(Count::make()->icons()),
        TextColumn::computed('late', fn (): bool => true)->summarize(Count::make()),
        TextColumn::relationship($repair->mechanic->name)->summarize(Count::make()),
    ])))->toBe([
        'TextColumn [title]: its sum summary takes a number, and the column holds text. Take another column, or cast it in the model.',
        'TextColumn [title]: its Two words summary has a summary\'s name that isn\'t in snake case, as `languages` is.',
        'TextColumn [paid]: its range summary takes text or a number or a date, and the column holds a boolean. Take another column, or cast it in the model.',
        'TextColumn [notes] has two summaries of one kind or name: keep one.',
        'TextColumn [minutes] counts icons(), which only an IconColumn draws.',
        'TextColumn [minutes]: its count summary has the locale [no locale], which isn\'t a BCP 47 tag.',
        'IconColumn [position] counts icons(), and names none with icons().',
        'TextColumn [late] summarizes values that aren\'t of a column of the model\'s own.',
        'TextColumn [mechanic.name] summarizes values that aren\'t of a column of the model\'s own.',
    ]);
});
