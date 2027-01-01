<?php

declare(strict_types=1);

use Carbon\CarbonImmutable;
use Halogen\Eloquent\Columns;
use Halogen\Events\RecordUpdated;
use Halogen\Schema\CalendarView;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\PlannerView;
use Halogen\Table\Board;
use Halogen\Table\Calendar;
use Halogen\Table\Pagination;
use Halogen\Table\Planner;
use Halogen\Table\SelectColumn;
use Halogen\Table\Sort;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TextInputColumn;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\Fixtures\Workshop\Mechanic;
use Halogen\Tests\Fixtures\Workshop\Repair;
use Halogen\Tests\Fixtures\Workshop\Stage;
use Halogen\Tests\Parity\Post;
use Halogen\Tests\WorkshopTestCase;
use Illuminate\Auth\Access\Response;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Exceptions;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;
use function Pest\Laravel\travelTo;

uses(WorkshopTestCase::class);

beforeEach(fn () => actingAs(user('editor')));

/** @return array<int, int> */
function lanes(string $query): array
{
    /** @var array<int, int> */
    return array_column((array) bench($query)['boardColumns'], 'total', 'value');
}

it('shows the first records of each column of a board, and counts them', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)->searchable()])->paginated([2, 5])->defaultSort($repair->id)
        ->board(Board::enum($repair->stage)->only(Stage::Done, Stage::Waiting)->nullable()));
    foreach ([Stage::Waiting, Stage::Done, null, Stage::Done, Stage::OnBench, Stage::Done] as $at => $stage) {
        repair(['title' => "Kettle {$at}", 'stage' => $stage]);
    }

    $board = bench('layout=board&group=stage&page=2');
    expect(data_get($board, 'records.data.*.title'))->toBe(['Kettle 2', 'Kettle 1', 'Kettle 3', 'Kettle 0'])
        ->and(data_get($board, 'records.data.0.stage'))->toBeNull()
        ->and(data_get($board, 'records.total'))->toBe(5)
        ->and($board['boardColumns'])->toEqual([['total' => 1, 'value' => null], ['total' => 3, 'value' => 'done'], ['total' => 1, 'value' => 'waiting']])
        ->and($board['query'])->toMatchArray(['layout' => 'board', 'page' => null, 'group' => null])
        ->and(data_get(bench('layout=board&limits[done]=3&limits[]=0'), 'records.data.*.title'))->toBe(['Kettle 2', 'Kettle 1', 'Kettle 3', 'Kettle 5', 'Kettle 0'])
        ->and(lanes('layout=board&search=3'))->toBe(['' => 0, 'done' => 1, 'waiting' => 0])
        ->and(bench('layout=gantt'))->toMatchArray(['boardColumns' => null])
        ->and(data_get(bench('layout=calendar'), 'query'))->not->toHaveKey('layout');
});

it('has a column for each related record that the user lists', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->board(Board::relationship($repair->mechanic->name)));
    [$ada, $ghost] = [mechanic('Ada'), mechanic('Ghost')];
    repair(['mechanic_id' => $ada->id]);
    repair(['mechanic_id' => $ghost->id]);

    expect(bench('layout=board')['boardColumns'])->toEqual([['total' => 1, 'value' => (string) $ada->id, 'label' => 'Ada']])
        ->and(data_get(bench('layout=board'), 'records.total'))->toBe(1);
    switchTo(user('writer', 'writer@example.com'));
    expect(bench('layout=board'))->toMatchArray(['boardColumns' => []]);
});

it('has a column for as many related records as its limit', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->board(Board::relationship($repair->mechanic->name)->optionsLimit(1)));
    mechanic('Ada');
    mechanic('Bob');
    expect(data_get(bench('layout=board'), 'boardColumns.*.label'))->toBe(['Ada']);

    $repair = new Columns(Repair::class);
    expect(Board::enum($repair->stage)->optionsLimit(5)->problems())->toBe(['has no column for a related record, which optionsLimit() counts: start it with Board::relationship().'])
        ->and(Board::relationship($repair->mechanic->name)->optionsLimit(0)->problems())->toBe(['shows no column: give optionsLimit() one at least.']);
});

it("moves a card where the board's rule lets it, whether or not a cell shows the column", function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->board(Board::enum($repair->stage)->only(Stage::Waiting, Stage::Done)
        ->canMoveUsing(fn (Repair $repair, Stage $to, User $user): Response => $repair->minutes === null && $to === Stage::Done ? Response::deny("Note the minutes first, {$user->name}.") : Response::allow())));
    $repair = repair(['stage' => Stage::Waiting]);
    $move = fn (Repair $repair, mixed $to) => patchJson("/workshop/repairs/{$repair->id}/columns/stage", ['value' => $to]);

    $move($repair, 'done')->assertForbidden()->assertJsonPath('message', 'Note the minutes first, Ada Lovelace.');
    $move($repair, 'on_bench')->assertUnprocessable();
    $move($repair, null)->assertUnprocessable();
    $move($repair, 'waiting')->assertRedirect();
    $repair->update(['minutes' => 4]);
    $move($repair, 'done')->assertRedirect();
    expect($repair->refresh()->stage)->toBe(Stage::Done);
    $move(repair(['title' => 'Sealed']), 'waiting')->assertForbidden();
});

describe('the calendar', function () {
    beforeEach(function () {
        repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->defaultSort($repair->id)
            ->calendar(Calendar::make($repair->due_at)->end($repair->ends_at)->title($repair->title)->defaultView(CalendarView::Week)));
        // The panel's zone is seven hours ahead.
        repair(['title' => 'Late', 'due_at' => '2031-03-04 17:30:00', 'ends_at' => '2031-03-04 19:00:00']);
        repair(['title' => 'Long', 'due_at' => '2031-03-30 11:00:00', 'ends_at' => '2031-04-02 11:00:00']);
        repair(['title' => 'Open', 'due_at' => '2031-03-05 02:00:00']);
        repair(['title' => 'Never']);
    });

    it('shows the records of its days', function (string $query, array $titles) {
        $calendar = bench("layout=calendar&{$query}");
        expect(data_get($calendar, 'records.data.*.title'))->toBe($titles)->and(data_get($calendar, 'records.total'))->toBe(count($titles));
    })->with([
        ['calendar=month&date=2031-03-15', ['Late', 'Long', 'Open']],
        ['calendar=day&date=2031-03-05', ['Late', 'Open']],
        ['calendar=day&date=2031-03-04', []],
        ['calendar=day&date=2031-04-01', ['Long']],
        ['calendar=agenda&date=2031-04-20', ['Long']],
        ['date=2031-03-08', ['Late', 'Open']],
    ]);

    it('colors its records, and leaves the rows as they are', function () {
        repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->defaultSort($repair->id)
            ->calendar(Calendar::make($repair->due_at)->colorUsing(fn (Repair $repair): Color|CustomColor|null => match ($repair->title) {
                'Late' => Color::Danger,
                'Long' => new CustomColor('chlorine'),
                default => null,
            })));

        $rows = (array) data_get(bench('layout=calendar&date=2031-03-15'), 'records.data');
        expect(array_column($rows, '$layoutColor', 'title'))->toBe(['Late' => 'danger', 'Long' => 'custom:chlorine'])->and($rows)->toHaveCount(3)
            ->and(array_column((array) data_get(bench(), 'records.data'), '$layoutColor'))->toBe([]);
    });

    it('shows today in its default view where the query names no other', function () {
        travelTo('2031-03-04 18:00:00');
        expect(data_get(bench('layout=calendar&calendar=year&date=2031-02-30&page=3'), 'query'))->toMatchArray(['layout' => 'calendar', 'calendar' => 'week', 'date' => '2031-03-05', 'page' => null]);
    });

    it('moves and resizes a record, and writes no other column', function () {
        $late = Repair::query()->firstWhere('title', 'Late') ?? repair();
        $write = fn (string $column, array $sent) => patchJson("/workshop/repairs/{$late->id}/columns/{$column}", $sent);

        $write('due_at', ['value' => '2031-03-06T10:00:00Z', 'end' => '2031-03-06T12:00:00Z'])->assertRedirect();
        expect($late->refresh()->ends_at?->toIso8601ZuluString())->toBe('2031-03-06T12:00:00Z');
        $write('ends_at', ['value' => '2031-03-06T09:00:00Z'])->assertUnprocessable()->assertJsonValidationErrorFor('ends_at');
        $write('due_at', ['value' => '2031-03-06T13:00:00Z'])->assertUnprocessable();
        $write('ends_at', ['value' => '2031-03-06T13:00:00Z', 'end' => '2031-03-09T13:00:00Z'])->assertRedirect();
        $write('title', ['value' => 'Radio'])->assertNotFound();
        expect($late->refresh()->ends_at?->toIso8601ZuluString())->toBe('2031-03-06T13:00:00Z');
    });
});

/**
 * The repairs in a row for each mechanic.
 *
 * @param  Columns<Repair>  $repair
 */
function rota(Columns $repair, ?Closure $unavailable = null): Table
{
    $planner = Planner::make($repair->due_at)->end($repair->ends_at)->relationship($repair->mechanic->name)->nullable()->title($repair->title)->hours('08:00', '18:00');

    return Table::make([TextColumn::make($repair->title)])->defaultSort($repair->id)->planner($unavailable === null ? $planner : $planner->unavailableUsing($unavailable));
}

describe('the planner', function () {
    $keyOf = fn (string $name): int => Mechanic::query()->where('name', $name)->sole()->id;

    beforeEach(function () {
        [$ada, $bob, $ghost] = [mechanic('Ada'), mechanic('Bob'), mechanic('Ghost')];
        repairs(rota(...));
        // The panel's zone is seven hours ahead.
        repair(['title' => 'Late', 'mechanic_id' => $ada->id, 'due_at' => '2031-03-04 17:30:00', 'ends_at' => '2031-03-04 19:00:00']);
        repair(['title' => 'Open', 'due_at' => '2031-03-05 02:00:00']);
        repair(['title' => 'Haunted', 'mechanic_id' => $ghost->id, 'due_at' => '2031-03-05 02:00:00']);
        repair(['title' => 'Long', 'mechanic_id' => $bob->id, 'due_at' => '2031-03-30 11:00:00', 'ends_at' => '2031-04-02 11:00:00']);
    });

    it('shows a row for each related record, with its records and the time that it is not free', function () use ($keyOf) {
        [$ada, $bob, $asked] = [$keyOf('Ada'), $keyOf('Bob'), []];
        $unavailable = function (array $rows, CarbonImmutable $from, CarbonImmutable $until) use ($ada, &$asked): array {
            $asked[] = [$rows, $from->toIso8601ZuluString(), $until->toIso8601ZuluString()];

            return [[$ada, $from->addHours(12), $from->addHours(13)], [999, $from, $until]];
        };
        repairs(fn (Columns $repair): Table => rota($repair, $unavailable));
        $planner = bench('layout=planner&date=2031-03-05');

        expect($planner['query'])->toMatchArray(['layout' => 'planner', 'planner' => 'day', 'date' => '2031-03-05'])
            ->and(data_get($planner, 'resource.table.planner'))->toEqual(['start' => 'due_at', 'end' => 'ends_at', 'row' => 'mechanic_id', 'title' => 'title', 'hours' => ['from' => '08:00', 'until' => '18:00']])
            ->and($planner['plannerRows'])->toEqual([
                ['value' => null],
                ['value' => (string) $ada, 'label' => 'Ada', 'unavailable' => [['start' => '2031-03-05T05:00:00.000000Z', 'end' => '2031-03-05T06:00:00.000000Z']]],
                ['value' => (string) $bob, 'label' => 'Bob'],
            ])
            ->and(data_get($planner, 'records.data.*.title'))->toBe(['Late', 'Open'])
            ->and(data_get($planner, 'records.data.*.mechanic_id'))->toBe([$ada, null])
            ->and($asked)->toBe([[[$ada, $bob], '2031-03-04T17:00:00Z', '2031-03-05T17:00:00Z']])
            ->and(bench()['plannerRows'])->toBeNull();
    });

    it('shows the records of its days', function (string $query, array $titles) {
        expect(data_get(bench("layout=planner&{$query}"), 'records.data.*.title'))->toBe($titles);
    })->with([
        ['planner=month&date=2031-03-15', ['Late', 'Open', 'Long']],
        ['planner=month&date=2031-04-20', ['Long']],
        ['planner=week&date=2031-03-08', ['Late', 'Open']],
        ['planner=day&date=2031-03-04', []],
        ['planner=year&date=2031-04-01', ['Long']],
    ]);

    it('colors its records, and leaves the other layouts as they are', function () {
        repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->defaultSort($repair->id)
            ->calendar(Calendar::make($repair->due_at))
            ->planner(Planner::make($repair->due_at)->relationship($repair->mechanic->name)->nullable()
                ->colorUsing(fn (Repair $repair): ?Color => $repair->title === 'Late' ? Color::Danger : null)));
        $colors = fn (string $query): array => array_column((array) data_get(bench($query), 'records.data'), '$layoutColor', 'title');

        expect($colors('layout=planner&date=2031-03-05'))->toBe(['Late' => 'danger'])
            ->and($colors('layout=calendar&date=2031-03-05'))->toBe([])
            ->and($colors(''))->toBe([]);
    });

    it('has no row of a related record for a user who lists none', function () {
        switchTo(user('writer', 'writer@example.com'));
        $planner = bench('layout=planner&date=2031-03-05');
        expect($planner['plannerRows'])->toBe([['value' => null]])->and(data_get($planner, 'records.data.*.title'))->toBe(['Open']);
    });

    it('moves a record to another time and another row at once', function () use ($keyOf) {
        $bob = $keyOf('Bob');
        $late = Repair::query()->where('title', 'Late')->sole();
        $move = fn (array $sent) => patchJson("/workshop/repairs/{$late->id}/columns/due_at", $sent);

        $move(['value' => '2031-03-06T10:00:00Z', 'end' => '2031-03-06T12:00:00Z', 'row' => (string) $bob])->assertRedirect();
        expect($late->refresh()->only('mechanic_id'))->toBe(['mechanic_id' => $bob])
            ->and($late->due_at?->toIso8601ZuluString())->toBe('2031-03-06T10:00:00Z')
            ->and($late->ends_at?->toIso8601ZuluString())->toBe('2031-03-06T12:00:00Z');

        $move(['value' => '2031-03-07T10:00:00Z', 'end' => '2031-03-07T12:00:00Z', 'row' => '999'])->assertUnprocessable()->assertJsonValidationErrorFor('mechanic_id');
        $move(['value' => '2031-03-07T10:00:00Z', 'end' => '2031-03-07T12:00:00Z'])->assertRedirect();
        expect($late->refresh()->mechanic_id)->toBe($bob);
        $move(['value' => '2031-03-07T10:00:00Z', 'end' => '2031-03-07T12:00:00Z', 'row' => null])->assertRedirect();
        expect($late->refresh()->mechanic_id)->toBeNull();
        patchJson("/workshop/repairs/{$late->id}/columns/mechanic_id", ['value' => (string) $bob])->assertNotFound();
    });
});

it("asks the board's rule for a move to another row of the planner by the same column", function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->planner(Planner::make($repair->due_at)->relationship($repair->mechanic->name)->nullable())
        ->board(Board::relationship($repair->mechanic->name)->canMoveUsing(fn (Repair $repair, ?int $to): bool => $to !== null && $to !== $repair->mechanic_id)));
    $ada = mechanic('Ada');
    $repair = repair(['mechanic_id' => $ada->id, 'due_at' => '2031-03-05 02:00:00']);
    $move = fn (array $sent) => patchJson("/workshop/repairs/{$repair->id}/columns/due_at", ['value' => '2031-03-06T02:00:00Z', ...$sent]);

    $move(['row' => null])->assertForbidden();
    $move(['row' => (string) $ada->id])->assertRedirect();
    $move([])->assertRedirect();
    expect($repair->refresh()->mechanic_id)->toBe($ada->id);
});

it('shows columns of days by the week, and tells when a row is not free until the last of them', function () {
    $post = new Columns(Post::class);
    $asked = [];
    $planner = Planner::make($post->embargo_on)->relationship($post->author->name)->unavailableUsing(function (array $rows, CarbonImmutable $from, CarbonImmutable $until) use (&$asked): array {
        $asked = [$rows, $from->format('Y-m-d H:i'), $until->format('Y-m-d H:i')];

        return [[3, $from, $from->addDay()]];
    });

    expect($planner->viewOf(null))->toBe(PlannerView::Week)
        ->and($planner->viewOf(PlannerView::Day))->toBe(PlannerView::Week)
        ->and($planner->viewOf(PlannerView::Month))->toBe(PlannerView::Month)
        ->and(wire($planner->unavailable(['3', '4'], PlannerView::Month, '2031-02-14')))->toEqual(['3' => [['start' => '2031-02-01', 'end' => '2031-02-02']]])
        ->and($asked)->toBe([[3, 4], '2031-02-01 00:00', '2031-02-28 00:00'])
        ->and($planner->unavailable([], PlannerView::Month, '2031-02-14'))->toBe([]);
});

it('names what a planner can not show', function () {
    $repair = new Columns(Repair::class);
    $post = new Columns(Post::class);
    $planner = fn (): Planner => Planner::make($repair->due_at)->relationship($repair->mechanic->name);

    expect($planner()->hours('18:00', '00:00')->problems())->toBe([])
        ->and($planner()->hours('00:00', '24:00')->problems())->toBe([])
        ->and($planner()->hours('18:00', '08:00')->optionsLimit(0)->problems())->toBe(['shows no row: give optionsLimit() one at least.', "has hours that end at [08:00], which isn't after [18:00]."])
        ->and($planner()->hours('8:00', '18:00')->problems())->toContain("shows the hours from [8:00] until [18:00], which aren't two times of a day such as 08:00.")
        ->and(Planner::make($repair->due_at)->problems())->toBe(['has no rows: call relationship().'])
        ->and(Planner::make($post->embargo_on)->relationship($post->author->name)->defaultView(PlannerView::Day)->hours('08:00', '18:00')->problems())->toBe([
            'starts a record at [embargo_on], a day, which has no hours: open it on the week or the month.',
            'starts a record at [embargo_on], a day, which has no hours: drop hours().',
        ])
        ->and(Table::make([])->calendar(Calendar::make($repair->due_at)->end($repair->ends_at))->planner($planner()->end($repair->created_at))->problems())
        ->toBe(['calendar() and planner() start a record at one column and end it at two. A move writes one end, so give both the same.'])
        ->and(Table::make([])->infiniteScroll()->planner($planner())->problems())
        ->toBe(['board() loads more of each column on its own, and calendar() and planner() every record of their days. Drop them, or the pages by cursor.'])
        ->and(tableProblems(fn (Columns $repair): Table => Table::make([])->planner(Planner::make($repair->created_at)->relationship($repair->mechanic->name))))
        ->toBe(['the planner writes [created_at] through the form\'s field of that column, which the form needs on the edit page.']);
});

it('offers no layout by a column that the user may not see', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])
        ->board(Board::make($repair->code)->columns(['K-9' => 'K-9']))->calendar(Calendar::make($repair->due_at)->title($repair->code)));
    $repair = repair(['code' => 'K-9', 'due_at' => now()]);

    $list = bench('layout=board');
    expect(data_get($list, 'resource.table'))->not->toHaveKey('board')->toHaveKey('calendar', ['start' => 'due_at'])
        ->and($list['query'])->not->toHaveKey('layout')->and($list)->not->toHaveKey('boardColumns')
        ->and(data_get($list, 'records.data.0'))->not->toHaveKey('code');
    patchJson("/workshop/repairs/{$repair->id}/columns/code", ['value' => 'K-9'])->assertNotFound();
});

it('keeps the records in place for a user who may not see when they end', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title), TextColumn::make($repair->ends_at)->visibleFor('seeCode')])
        ->calendar(Calendar::make($repair->due_at)->end($repair->ends_at))->planner(Planner::make($repair->due_at)->end($repair->ends_at)->relationship($repair->mechanic->name)));
    $repair = repair(['due_at' => '2031-03-05 02:00:00', 'ends_at' => '2031-03-05 03:00:00']);
    $move = fn () => patchJson("/workshop/repairs/{$repair->id}/columns/due_at", ['value' => '2031-03-05T02:30:00Z', 'end' => '2031-03-05T03:30:00Z']);

    expect(data_get(bench(), 'resource.table.calendar'))->toEqual(['start' => 'due_at', 'withoutMoves' => true])
        ->and(data_get(bench(), 'resource.table.planner'))->toEqual(['start' => 'due_at', 'row' => 'mechanic_id', 'withoutMoves' => true]);
    $move()->assertNotFound();
    switchTo(user('admin', 'admin@example.com'));
    $move()->assertRedirect();
});

it('moves no record whose form hides its end', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->calendar(Calendar::make($repair->due_at)->end($repair->ends_at)));
    $repair = repair(['title' => 'Open-ended', 'due_at' => '2031-03-05 02:00:00', 'ends_at' => '2031-03-05 03:00:00']);
    $write = fn (string $column, array $sent) => patchJson("/workshop/repairs/{$repair->id}/columns/{$column}", $sent);

    $write('due_at', ['value' => '2031-03-05T02:30:00Z', 'end' => '2031-03-05T03:30:00Z'])->assertForbidden();
    $write('ends_at', ['value' => '2031-03-05T03:30:00Z'])->assertForbidden();
    expect($repair->refresh()->due_at?->toIso8601ZuluString())->toBe('2031-03-05T02:00:00Z');
    $write('due_at', ['value' => '2031-03-05T02:30:00Z'])->assertRedirect();
    expect($repair->refresh()->due_at?->toIso8601ZuluString())->toBe('2031-03-05T02:30:00Z');
});

it('keeps a run on every match to the records of the layout', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->board(Board::enum($repair->stage)->only(Stage::Waiting)));
    repair(['stage' => Stage::Waiting]);
    $done = repair(['stage' => Stage::Done]);

    postJson('/workshop/repairs/bulk-actions/delete?layout=board', ['all' => true])->assertRedirect();
    expect(Repair::query()->pluck('id')->all())->toBe([$done->id]);
    foreach (['layout=calendar', 'calendar=decade', 'planner=year', 'date=2031-02-30'] as $unread) {
        postJson("/workshop/repairs/bulk-actions/delete?{$unread}", ['all' => true]);
    }
    expect(Repair::query()->count())->toBe(1);
});

describe('the order', function () {
    beforeEach(fn () => repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->reorderable($repair->position)));

    it('writes the new position of each record at once', function () {
        Event::fake(RecordUpdated::class);
        [$a, $b, $c] = [repair(['position' => 1]), repair(['position' => 2]), repair(['position' => 9])];

        post('/workshop/repairs/reorderings', ['keys' => [(string) $a->id, (string) $c->id, (string) $b->id]])->assertRedirect()->assertSessionMissing('inertia.flash_data');
        expect(Repair::query()->orderBy('position')->pluck('id')->all())->toBe([$a->id, $c->id, $b->id])->and($b->refresh()->position)->toBe(3);
        Event::assertDispatchedTimes(RecordUpdated::class, 2);
    });

    it('keeps the new order though a listener of it fails', function () {
        Exceptions::fake();
        [$a, $b] = [repair(['position' => 1]), repair(['position' => 2])];
        Event::listen(RecordUpdated::class, fn () => throw new RuntimeException('The shelf is full.'));

        post('/workshop/repairs/reorderings', ['keys' => [(string) $b->id, (string) $a->id]])->assertRedirect()->assertSessionMissing('inertia.flash_data');
        expect($b->refresh()->position)->toBe(1)->and($a->refresh()->position)->toBe(2);
        Exceptions::assertReported(RuntimeException::class);
    });

    it('writes nothing for a list that changed, or for keys that it has no records of', function () {
        [$a, $b] = [repair(['position' => 1]), repair(['position' => 2])];
        $reorder = fn (array $keys) => postJson('/workshop/repairs/reorderings', ['keys' => $keys]);

        $reorder([(string) $b->id])->assertRedirect()->assertSessionHas('inertia.flash_data.toasts.0.status', 'danger');
        $reorder([(string) $b->id, '999'])->assertNotFound();
        $reorder([(string) $b->id, 'x'])->assertNotFound();
        $reorder([(string) $b->id, (string) $b->id])->assertUnprocessable();
        $reorder([])->assertUnprocessable();
        expect($a->refresh()->position)->toBe(1);
    });

    it("asks the policy's reorder", function () {
        switchTo(user('writer', 'writer@example.com'));
        $repair = repair();
        postJson('/workshop/repairs/reorderings', ['keys' => [(string) $repair->id]])->assertForbidden();
        expect(data_get(bench(), 'resource.table'))->not->toHaveKey('reorderable');
    });
});

it('orders no board that leaves out some of the cases', function () {
    $repair = new Columns(Repair::class);
    $problems = fn (Board $board): array => Table::make([])->reorderable($repair->position)->board($board)->problems();

    expect($problems(Board::enum($repair->stage)))->toBe([])
        ->and($problems(Board::enum($repair->stage)->only(...Stage::cases())))->toBe([])
        ->and($problems(Board::enum($repair->stage)->only(Stage::Waiting)))->toBe(['reorderable() orders the whole list, and only() keeps some of it off the board. Drop only().']);
});

it('shows an order on one page, sorted by its positions', function () {
    $repair = new Columns(Repair::class);
    $order = fn (): Table => Table::make([])->paginated([5, 10])->reorderable($repair->position);

    expect($order()->problems())->toBe([])
        ->and($order()->pagination)->toBe(Pagination::None)
        ->and($order()->defaultSort)->toEqual([Sort::ascending($repair->position)])
        ->and($order()->defaultSort($repair->position, SortDirection::Descending)->problems())->toBe([])
        ->and($order()->defaultSort($repair->title)->problems())->toBe(['reorderable() lists the records by its column alone. Drop defaultSort(), or sort by that column.'])
        ->and($order()->infiniteScroll()->problems())->toBe(['reorderable() shows every record on one page. Drop the pages by cursor.']);
});

it('names what a layout or a cell can not write', function () {
    expect(tableProblems(fn (Columns $repair): Table => Table::make([
        TextInputColumn::make($repair->notes),
        SelectColumn::make($repair->mechanic_id)->options(['1' => 'Ada'])->searchableOptions(),
        SelectColumn::make($repair->title),
    ])->board(Board::make($repair->position)->columns([]))->calendar(Calendar::make($repair->due_at)->end($repair->ends_at))->defaultSort($repair->title)->reorderable($repair->position)))->toBe([
        'SelectColumn [title] offers nothing: call options().',
        'reorderable() lists the records by its column alone. Drop defaultSort(), or sort by that column.',
        'the board has no columns: call columns().',
        'TextInputColumn writes [notes] through the form\'s field of that column, which the form needs on the edit page.',
        'the board writes [position] through the form\'s field of that column, which the form needs on the edit page.',
    ]);
});

it('puts a created record last in the list whose order the user sets', function (SortDirection $direction, array $before, array $after) {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->defaultSort($repair->position, $direction)->reorderable($repair->position));
    foreach ($before as $title => $position) {
        repair(['title' => $title, 'position' => $position]);
    }

    postJson('/workshop/repairs', ['title' => 'Lamp', 'stage' => 'waiting'])->assertRedirect();
    expect(Repair::query()->orderBy('position', $direction === SortDirection::Descending ? 'desc' : 'asc')->pluck('position', 'title')->all())->toBe($after);
})->with([
    'up' => [SortDirection::Ascending, ['Kettle' => 1, 'Radio' => 4], ['Kettle' => 1, 'Radio' => 4, 'Lamp' => 5]],
    'down' => [SortDirection::Descending, ['Kettle' => 7, 'Radio' => 4], ['Kettle' => 7, 'Radio' => 4, 'Lamp' => 3]],
    'down to the first' => [SortDirection::Descending, ['Kettle' => 2, 'Radio' => 1], ['Kettle' => 3, 'Radio' => 2, 'Lamp' => 1]],
    'into an empty list' => [SortDirection::Ascending, [], ['Lamp' => 1]],
]);
