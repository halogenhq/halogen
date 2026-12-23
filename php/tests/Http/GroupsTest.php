<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Table\Group;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Workshop\Mechanic;
use Halogen\Tests\Fixtures\Workshop\Stage;
use Halogen\Tests\WorkshopTestCase;

use function Pest\Laravel\actingAs;

uses(WorkshopTestCase::class);

beforeEach(fn () => actingAs(user('editor')));

/** @return list<array{string|null, string|null, int, int}> */
function groupsOf(string $query): array
{
    /** @var list<array{key: string|null, title: string|null, start: int, count: int}> $groups */
    $groups = bench($query)['groups'];

    return array_map(fn (array $group): array => [$group['key'], $group['title'], $group['start'], $group['count']], $groups);
}

function mechanic(string $name): Mechanic
{
    return Mechanic::query()->create(['name' => $name]);
}

it('groups by the cases of an enum in their order, with the records without one last', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)->sortable()])->groups([Group::enum($repair->stage)->collapsible()])->defaultGroup($repair->stage));
    foreach ([null, Stage::Done, Stage::Waiting, Stage::OnBench, Stage::Done] as $at => $stage) {
        repair(['title' => "Kettle {$at}", 'stage' => $stage]);
    }

    expect(groupsOf('sort=-title'))->toBe([['waiting', 'Waiting', 0, 1], ['on_bench', 'On bench', 1, 1], ['done', 'Done', 2, 2], [null, null, 4, 1]])
        ->and(data_get(bench('sort=-title'), 'records.data.*.title'))->toBe(['Kettle 2', 'Kettle 3', 'Kettle 4', 'Kettle 1', 'Kettle 0'])
        ->and(array_column(groupsOf('group=-stage'), 0))->toBe(['done', 'on_bench', 'waiting', null])
        ->and(bench('group='))->toMatchArray(['groups' => null])
        ->and(bench('group=title')['groups'])->toBeNull()
        ->and(data_get(bench(), 'resource.table.groups'))->toEqual([['collapsible' => true, 'label' => 'Stage', 'name' => 'stage']])
        ->and(data_get(bench(), 'resource.table.defaultGroup'))->toBe(['column' => 'stage', 'descending' => false]);
});

it('keeps two texts apart that differ in their case', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->groups([Group::make($repair->notes)]));
    foreach (['a', 'A', 'a', 'A', 'b'] as $notes) {
        repair(['notes' => $notes]);
    }

    expect(array_column(groupsOf('group=notes'), 3))->toBe([2, 2, 1]);
});

it('groups by the day in the time zone of the user', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->groups([Group::date($repair->due_at)->descending()])->defaultGroup($repair->due_at));
    foreach (['2026-12-01 16:59:59', '2026-12-01 17:00:00', '2026-12-02 03:00:00', null] as $at) {
        repair(['due_at' => $at]);
    }

    expect(array_map(fn (array $group): array => [$group[0], $group[3]], groupsOf('')))->toBe([['2026-12-02', 2], ['2026-12-01', 1], [null, 1]]);
});

it('groups by the related record, and keeps two of one name apart', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->groups([Group::relationship($repair->mechanic->name)]));
    [$ada, $twin, $bob] = [mechanic('ada'), mechanic('ada'), mechanic('Bob')];
    foreach ([$bob, $twin, null, $ada, $twin] as $mechanic) {
        repair(['mechanic_id' => $mechanic?->id]);
    }

    expect(groupsOf('group=mechanic__name'))->toBe([[(string) $ada->id, 'ada', 0, 1], [(string) $twin->id, 'ada', 1, 2], [(string) $bob->id, 'Bob', 3, 1], [null, null, 4, 1]])
        ->and(array_column(groupsOf('group=-mechanic__name'), 1))->toBe(['Bob', 'ada', 'ada', null]);
});

it('offers no group by what the user may not see', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title), TextColumn::make($repair->code)->visibleFor('seeCode')])->groups([Group::make($repair->code)])->defaultGroup($repair->code));
    repair(['code' => 'K-9']);

    expect(bench('group=code')['groups'])->toBeNull()
        ->and((string) json_encode(bench('group=code')))->not->toContain('code"');
    switchTo(user('admin', 'admin@example.com'));
    expect(groupsOf(''))->toBe([['K-9', 'K-9', 0, 1]]);
});

it('pages a grouped list by cursor', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])->groups([Group::make($repair->position)])->cursorPaginate()->paginated([2]));
    foreach ([2, 1, 2, 1] as $position) {
        repair(['position' => $position]);
    }

    $first = bench('group=-position');
    expect($first['groups'])->toBe([['count' => 2, 'key' => '2', 'start' => 0, 'title' => '2']])
        ->and(bench('group=-position&cursor=forged')['groups'])->toBe($first['groups']);
    $next = data_get($first, 'records.next_cursor');
    assert(is_string($next));
    expect(data_get(bench('group=-position&cursor='.urlencode($next)), 'groups.0.key'))->toBe('1')
        // A cursor of another order is none.
        ->and(data_get(bench('group=position&cursor='.urlencode($next)), 'groups.0.key'))->toBe('1');
});

it('searches one column under its own header, beside the search of the list', function () {
    repairs(fn (Columns $repair): Table => Table::make([
        TextColumn::make($repair->title)->searchable(),
        TextColumn::make($repair->notes)->searchableIndividually()->withoutListSearch(),
        TextColumn::make($repair->code)->searchableIndividually()->visibleFor('seeCode'),
    ]));
    repair(['title' => 'Kettle', 'notes' => 'Leaks at the base', 'code' => 'K-9']);
    repair(['title' => 'Leaky pump']);

    $titles = fn (string $query): mixed => data_get(bench($query), 'records.data.*.title');
    expect($titles('search_columns[notes]=base+leaks'))->toBe(['Kettle'])
        // The placeholder names the columns that the list's search looks in.
        ->and(data_get(bench(), 'resource.table.columns.*.searchable'))->toBe([true, false])
        ->and($titles('search_columns[notes]=base&search=pump'))->toBe([])
        ->and($titles('search=leak'))->toBe(['Leaky pump'])
        ->and($titles('search_columns[title]=Kettle'))->toHaveCount(2)
        ->and($titles('search_columns[code]=nothing'))->toHaveCount(2)
        ->and($titles('search_columns[]=x&search_columns[notes][a]=b'))->toHaveCount(2)
        ->and(data_get(bench('search_columns[notes]=+base+&search_columns[code]=x'), 'query.searchColumns'))->toBe(['notes' => 'base']);
});
