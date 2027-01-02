<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Events\RecordUpdated;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Form\TreeSelect;
use Halogen\Table\Board;
use Halogen\Table\Group;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\Fixtures\Newsroom\Series;
use Halogen\Tests\Fixtures\Newsroom\SeriesResource;
use Halogen\Tests\NewsroomTestCase;
use Illuminate\Support\Facades\Event;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

uses(NewsroomTestCase::class);

/** @param (Closure(Table, Columns<Series>): Table)|null $also */
function nests(?Closure $also = null, bool $isReorderable = true): Publication
{
    app()->bind(SeriesResource::class, fn () => new class($also, $isReorderable) extends SeriesResource
    {
        /** @param (Closure(Table, Columns<Series>): Table)|null $also */
        public function __construct(private readonly ?Closure $also, private readonly bool $isReorderable) {}

        public function table(Columns $series): Table
        {
            $table = parent::table($series)->defaultSort($series->position)->tree($series->parent);
            $table = $this->isReorderable ? $table->reorderable($series->position) : $table;

            return $this->also === null ? $table : ($this->also)($table, $series);
        }

        public function beforeReorder(array $records): void
        {
            session()->put('before', array_map(fn (Series $one): string => $one->title, $records));
        }
    });

    return publication('forge');
}

function placed(Publication $publication, string $title, ?Series $under = null, int $position = 1): Series
{
    return Series::query()->create(['publication_id' => $publication->id, 'title' => $title, 'parent_id' => $under?->id, 'position' => $position]);
}

/** @return TestResponse<Response> */
function moves(Series $series, ?Series $under = null, ?Series $before = null): TestResponse
{
    return postJson('/newsroom/forge/series/reorderings', ['key' => (string) $series->id, 'parent' => $under === null ? null : (string) $under->id, 'before' => $before === null ? null : (string) $before->id, 'version' => '*']);
}

/** @return array<string, mixed> */
function treeOf(string $query = ''): array
{
    return wire(propsOf(get("/newsroom/forge/series{$query}"), 'ResourcesIndexProps'));
}

/** @return list<string> The titles under a parent, in their order. */
function under(?Series $parent): array
{
    /** @var list<string> */
    return Series::query()->where('parent_id', $parent?->id)->orderBy('position')->orderBy('id')->pluck('title')->all();
}

it('says which record each is under, and of one whose parent the list lacks that it has one', function () {
    $forge = nests();
    actingAs(editor($forge));
    $a = placed($forge, 'A');
    $b = placed($forge, 'B', $a);
    $theirs = placed(publication('anvil'), 'Theirs');
    $c = placed($forge, 'C', $theirs, 2);

    $list = treeOf();
    expect(data_get($list, 'resource.table'))->toHaveKey('reorderable', true)->toHaveKey('tree')
        ->and($list['recordParents'])->toEqual([$b->id => (string) $a->id, $c->id => null]);
});

it('lists the records flat in another order, or a part of them', function (string $query) {
    $forge = nests(fn (Table $table, Columns $series): Table => $table->board(Board::make($series->desk)->columns(['news' => 'News'])), isReorderable: false);
    actingAs(editor($forge));
    placed($forge, 'B', placed($forge, 'A'));

    expect(treeOf($query))->toHaveKey('recordParents', null);
})->with(['?search=A', '?layout=board']);

it('lists the records flat past the most that a page holds', function () {
    $forge = nests(fn (Table $table): Table => $table->maxSelectableRecords(100));
    actingAs(editor($forge));
    $a = placed($forge, 'A');
    foreach (range(2, 100) as $at) {
        placed($forge, "Under {$at}", $a, $at);
    }

    expect(treeOf()['recordParents'])->toHaveCount(99);
    placed($forge, 'One more', $a, 101);
    expect(treeOf()['recordParents'])->toBeNull();
});

it('puts a record in its place among those of one parent', function () {
    $forge = nests();
    actingAs(editor($forge));
    [$a, $b] = [placed($forge, 'A'), placed($forge, 'B', position: 2)];
    [$one, $two, $three] = [placed($forge, 'One', $a), placed($forge, 'Two', $a, 2), placed($forge, 'Three', $a, 3)];
    $four = placed($forge, 'Four', $b, 7);
    Event::fake(RecordUpdated::class);

    moves($three, $a, $one)->assertRedirect()->assertSessionMissing('inertia.flash_data')->assertSessionHas('before', ['Three', 'One', 'Two']);
    expect(under($a))->toBe(['Three', 'One', 'Two'])->and($four->refresh()->position)->toBe(7);
    Event::assertDispatchedTimes(RecordUpdated::class, 3);
    moves($three, $a)->assertRedirect();
    expect(under($a))->toBe(['One', 'Two', 'Three']);
    moves($two, $b, $four)->assertRedirect()->assertSessionHas('before', ['Two', 'Four']);
    expect(under($b))->toBe(['Two', 'Four'])->and($two->refresh()->position)->toBe(1)->and($four->refresh()->position)->toBe(2);
    moves($two, null, $a)->assertRedirect();
    expect(under(null))->toBe(['Two', 'A', 'B'])->and($two->refresh()->parent_id)->toBeNull();
});

it('takes no move among more records than the list shows as a tree', function () {
    $forge = nests(fn (Table $table): Table => $table->maxSelectableRecords(3));
    actingAs(editor($forge));
    $a = placed($forge, 'A');
    [$one, , $three] = [placed($forge, 'One', $a), placed($forge, 'Two', $a, 2), placed($forge, 'Three', $a, 3)];

    moves($three, $a, $one)->assertSessionMissing('inertia.flash_data');
    expect(under($a))->toBe(['Three', 'One', 'Two']);
    placed($forge, 'Four', $a, 4);
    moves($one, $a, $three)->assertRedirect()->assertSessionHas('inertia.flash_data.toasts.0.status', 'danger');
    expect(under($a))->toBe(['Three', 'One', 'Two', 'Four']);
});

it('counts the places from the last where the list sorts them down', function () {
    $forge = nests(fn (Table $table, Columns $series): Table => $table->defaultSort($series->position, SortDirection::Descending));
    actingAs(editor($forge));
    [$a, $b, $c] = [placed($forge, 'A', position: 3), placed($forge, 'B', position: 2), placed($forge, 'C')];

    moves($c, null, $a)->assertRedirect();
    expect([$c->refresh()->position, $a->refresh()->position, $b->refresh()->position])->toBe([3, 2, 1]);
});

it('writes nothing for a place that the tree lacks', function () {
    $forge = nests(fn (Table $table): Table => $table->maxDepth(3));
    actingAs(editor($forge));
    $a = placed($forge, 'A');
    $b = placed($forge, 'B', $a);
    $c = placed($forge, 'C', $b);
    $other = placed($forge, 'Other', position: 2);
    $below = placed($forge, 'Below', $other);
    $refused = function (Series $series, ?Series $under, ?Series $before = null): void {
        $stored = Series::query()->orderBy('id')->get()->toArray();
        moves($series, $under, $before)->assertRedirect()->assertSessionHas('inertia.flash_data.toasts.0.status', 'danger');
        expect(Series::query()->orderBy('id')->get()->toArray())->toBe($stored);
    };

    $refused($a, $a);
    $refused($a, $c);
    $refused($other, $b);
    $refused($below, $c);
    $refused($other, null, $c);
    $refused($other, null, $other);
    moves($other, $a, $b)->assertRedirect();
    expect(under($a))->toBe(['Other', 'B']);
});

it('keeps a record that is too deep already where it is, and lets it move there', function () {
    $forge = nests(fn (Table $table): Table => $table->maxDepth(1));
    actingAs(editor($forge));
    $a = placed($forge, 'A');
    [$b, $c] = [placed($forge, 'B', $a), placed($forge, 'C', $a, 2)];

    moves($c, $a, $b)->assertSessionMissing('inertia.flash_data');
    expect(under($a))->toBe(['C', 'B']);
    patchJson("/newsroom/forge/series/{$b->id}", ['title' => 'Renamed', 'parent_id' => (string) $a->id])->assertSessionHasNoErrors();
    expect($b->refresh()->title)->toBe('Renamed');
});

it('refuses a parent in the form that leaves too few levels', function () {
    $forge = nests(fn (Table $table): Table => $table->maxDepth(2));
    actingAs(editor($forge));
    $a = placed($forge, 'A');
    $b = placed($forge, 'B', $a);
    $c = placed($forge, 'C');

    postJson('/newsroom/forge/series', ['title' => 'New', 'desk' => 'news', 'parent_id' => (string) $b->id])->assertUnprocessable()->assertJsonValidationErrors(['parent_id' => 'The selected parent is invalid.']);
    postJson('/newsroom/forge/series', ['title' => 'New', 'desk' => 'news', 'parent_id' => (string) $a->id])->assertRedirect();
    patchJson("/newsroom/forge/series/{$a->id}", ['title' => 'A', 'parent_id' => (string) $c->id])->assertUnprocessable()->assertJsonValidationErrors('parent_id');
    patchJson("/newsroom/forge/series/{$c->id}", ['title' => 'C', 'parent_id' => (string) $a->id])->assertSessionHasNoErrors();
    expect($c->refresh()->parent_id)->toBe($a->id);
});

it('asks for reorder, and for update once the parent changes', function () {
    $forge = nests();
    actingAs(editor($forge));
    $a = placed($forge, 'A');
    $sealed = placed($forge, 'Sealed', position: 2);
    $sealed->update(['desk' => 'sealed']);
    $theirs = placed(publication('anvil'), 'Theirs');

    moves($sealed, null, $a)->assertRedirect()->assertSessionMissing('inertia.flash_data');
    expect(under(null))->toContain('Sealed')->and($sealed->refresh()->position)->toBe(1);
    moves($sealed, $a)->assertForbidden();
    moves($theirs)->assertNotFound();
    moves($a, $theirs)->assertNotFound();
    moves($a, null, $theirs)->assertNotFound();
    postJson('/newsroom/forge/series/reorderings', ['keys' => [(string) $a->id]])->assertUnprocessable();
    expect($sealed->refresh()->parent_id)->toBeNull();

    $intern = editor($forge);
    $intern->forceFill(['role' => 'intern'])->save();
    switchTo($intern);
    moves($sealed, null, $a)->assertForbidden();
    $table = data_get(treeOf(), 'resource.table');
    expect($table)->toHaveKey('tree')->and($table)->not->toHaveKey('reorderable');
});

it('compares the version that a move carries', function (Closure $version) {
    $forge = nests();
    actingAs(editor($forge));
    [$a, $b] = [placed($forge, 'A'), placed($forge, 'B', position: 2)];
    $shown = (array) treeOf()['recordVersions'];

    postJson('/newsroom/forge/series/reorderings', ['key' => (string) $b->id, 'parent' => (string) $a->id, 'before' => null, 'version' => $version($shown[$a->id], $shown[$b->id], $b)])
        ->assertRedirect()->assertSessionHas('inertia.flash_data.toasts.0.status', 'danger');
    expect($b->refresh()->parent_id)->toBeNull();
})->with([
    'no version' => [fn (): string => 'stale'],
    'a number' => [fn (): int => 1],
    'a weak one' => [fn (string $other, string $own): string => "W/{$own}"],
    "another record's" => [fn (string $other): string => $other],
    'an older one' => [fn (string $other, string $own, Series $series): string => etag($series, 'older')],
]);

it('moves no record that the form locks', function () {
    $forge = nests();
    actingAs(editor($forge));
    [$a, $locked] = [placed($forge, 'A'), placed($forge, 'Archived', position: 2)];

    moves($locked, $a)->assertConflict();
    expect($locked->refresh()->parent_id)->toBeNull();
});

it('names what a tree lacks', function () {
    $series = new Columns(Series::class);
    $table = fn (): Table => Table::make([TextColumn::make($series->title)])->defaultSort($series->position);

    expect($table()->tree($series->parent)->maxDepth(3)->problems())->toBe([])
        ->and($table()->maxDepth(3)->problems())->toBe([])
        ->and($table()->tree($series->publication)->problems())->toBe(["tree() needs a BelongsTo of the model to itself, which [publication] isn't."])
        ->and($table()->cursorPaginate()->tree($series->parent)->maxDepth(0)->tabs([Tab::make('all')])->groups([Group::make($series->desk)])->contentGrid(['md' => 2])
            ->expand(Infolist::make([TextEntry::make($series->title)]))->problems())->toBe([
                'maxDepth() takes one level or more, not 0.',
                'tree() shows every record on one page. Drop the pages by cursor.',
                'tree() shows every record under its parent, and a tab shows some of them. Drop the tabs.',
                'tree() puts each record under its parent, and a group under its own heading. Drop the groups.',
                'tree() nests rows, and a card has none. Drop the layout of cards.',
                'tree() opens what stands under a row, and expand() the row itself. Drop one.',
            ])
        ->and($table()->tree($series->parent)->reorderable($series->position)->board(Board::make($series->desk)->columns(['news' => 'News']))->problems())
        ->toBe(['reorderable() puts the records of a tree in order under each parent, and board() in one order of its own. Drop one.']);
});

it('moves only by a tree select that leaves the record out', function (?bool $leavesItOut, bool $isRefused) {
    $resource = new class($leavesItOut) extends SeriesResource
    {
        public function __construct(private readonly ?bool $leavesItOut) {}

        public function form(Columns $series): Form
        {
            $title = TextInput::make($series->title)->required()->maxLength(120);
            $parent = TreeSelect::relationship($series->parent->title, $series->parent->parent_id)->nullable();

            return Form::make(match ($this->leavesItOut) {
                null => [$title],
                false => [$title, $parent],
                true => [$title, $parent->ignoreRecord()],
            });
        }

        public function relationManagers(): array
        {
            return [];
        }

        public function table(Columns $series): Table
        {
            return parent::table($series)->defaultSort($series->position)->reorderable($series->position)->tree($series->parent);
        }
    };

    expect(str_contains(faults([$resource]), 'a move in the tree writes [parent_id] through the form\'s field of that column. Add TreeSelect::relationship() with ignoreRecord() to the form.'))->toBe($isRefused);
})->with([
    'none' => [null, true],
    'one that offers the record itself' => [false, true],
    'one that leaves it out' => [true, false],
]);

it('puts a record last among those of the parent that it is created under or moved to in its form', function () {
    $forge = nests();
    actingAs(editor($forge));
    $a = placed($forge, 'A', position: 3);
    placed($forge, 'B', position: 5);
    placed($forge, 'A1', $a, 4);
    placed(publication('anvil'), 'Theirs', position: 90);

    postJson('/newsroom/forge/series', ['title' => 'C', 'parent_id' => null])->assertRedirect();
    postJson('/newsroom/forge/series', ['title' => 'A2', 'parent_id' => $a->id])->assertRedirect();
    $moved = Series::query()->where('title', 'C')->sole();
    expect($moved->position)->toBe(6)->and(under($a))->toBe(['A1', 'A2'])
        ->and(Series::query()->where('title', 'A2')->value('position'))->toBe(5);

    patchJson("/newsroom/forge/series/{$moved->id}", ['title' => 'C', 'parent_id' => $a->id])->assertRedirect();
    expect(under($a))->toBe(['A1', 'A2', 'C'])->and($moved->refresh()->position)->toBe(6);
    patchJson("/newsroom/forge/series/{$a->id}", ['title' => 'A', 'parent_id' => null])->assertRedirect();
    expect($a->refresh()->position)->toBe(3);
});
