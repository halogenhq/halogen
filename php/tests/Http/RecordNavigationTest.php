<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Table\Group;
use Halogen\Table\Lens;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\AcademyTestCase;
use Halogen\Tests\Fixtures\Academy\Course;
use Halogen\Tests\Fixtures\Academy\CourseResource;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Illuminate\Database\Eloquent\Builder;

use function Pest\Laravel\get;

uses(AcademyTestCase::class);

/** @return array<string, mixed>|null What the edit page, or the View page, asks for beside the list. */
function beside(Course $course, string $list, string $page = '/edit'): ?array
{
    /** @var array<string, mixed>|null */
    return get("/academy/forge/courses/{$course->id}{$page}?".http_build_query(['list' => $list]), [
        'X-Inertia' => 'true',
        'X-Inertia-Version' => version('academy'),
        'X-Inertia-Partial-Component' => $page === '' ? 'Halogen/Resources/View' : 'Halogen/Resources/Edit',
        'X-Inertia-Partial-Data' => 'recordNavigation',
    ])->assertOk()->json('props.recordNavigation');
}

/** Each record of the list, opened from it, leads to the ones that the list shows beside it. */
function expectEachBeside(string $list, int $total): void
{
    parse_str($list, $query);
    $url = '/academy/forge/courses'.(isset($query['lens']) ? '/lenses/open-courses' : '')."?{$list}";
    /** @var list<int> $ids */
    $ids = data_get(wire(propsOf(get($url), 'ResourcesIndexProps')), 'records.data.*.id');

    expect($ids)->toHaveCount($total);
    foreach ($ids as $at => $id) {
        expect(beside(Course::query()->findOrFail($id), $list))->toBe([
            'next' => isset($ids[$at + 1]) ? (string) $ids[$at + 1] : null,
            'position' => $at + 1,
            'previous' => $at === 0 ? null : (string) $ids[$at - 1],
            'total' => $total,
        ]);
    }
}

it('follows the order of the list, its ties, its case and its missing values', function (string $list) {
    $forge = academy('chief');
    foreach ([['b', 'x'], ['A', null], ['a', 'y'], ['B', 'X'], ['c', null], ['a', null]] as [$title, $cover]) {
        $course = course($forge, $title, ['cover' => $cover, 'stage' => 'open']);
        foreach (range(1, $title === 'a' ? 2 : 1) as $number) {
            lesson($course, "lesson-{$number}");
        }
    }
    expectEachBeside($list, 6);
})->with(['', 'sort=title', 'sort=-title', 'sort=cover', 'sort=-cover', 'sort=cover,-title', 'lens=open-courses']);

it('follows the order of a total, and of the courses without one', function (string $list) {
    tableOfCourses(fn (Columns $course): Table => Table::make([
        TextColumn::make($course->title),
        TextColumn::sum($course->lessons->id)->sortable(),
        TextColumn::avg($course->lessons->id)->sortable(),
        TextColumn::max($course->lessons->slug)->sortable(),
    ]));
    $forge = academy('chief');
    foreach (['Go' => ['b'], 'Rust' => [], 'C' => ['a', 'c'], 'Zig' => [], 'Ada' => ['C']] as $title => $slugs) {
        $course = course($forge, $title);
        array_map(fn (string $slug) => lesson($course, $slug), $slugs);
    }

    expectEachBeside($list, 5);
})->with(['sort=lessons_sum_id', 'sort=-lessons_sum_id', 'sort=lessons_avg_id', 'sort=-lessons_avg_id', 'sort=lessons_max_slug', 'sort=-lessons_max_slug,lessons_avg_id']);

it('keeps the place of a record that left the list', function () {
    $forge = academy('chief');
    [$first, $second, $third] = [course($forge, 'Rust 1'), course($forge, 'Go'), course($forge, 'Rust 3')];

    expect(beside($second, 'search=Rust'))->toBe(['next' => (string) $third->id, 'position' => null, 'previous' => (string) $first->id, 'total' => 2]);
});

it('leads past the records whose page the user may not open, and to none out of reach', function () {
    $forge = academy('editor');
    $first = course($forge, 'First');
    foreach (range(1, 12) as $number) {
        course($forge, "Secret {$number}", ['secret' => true]);
    }
    $last = course($forge, 'Last');
    course(Publication::query()->where('slug', 'anvil')->sole(), 'Anvil');

    expect(beside($first, '')['next'] ?? null)->toBe((string) $last->id)
        ->and(beside($last, '', '')['previous'] ?? null)->toBe((string) $first->id)
        ->and(beside($last, '')['next'] ?? null)->toBeNull();
});

it('finds the record among the keys of a list that the host orders', function () {
    $forge = academy('chief');
    [$long, $short, $middle] = [course($forge, 'Erlang'), course($forge, 'C'), course($forge, 'Rust')];

    expect(beside($middle, 'lens=by-length'))->toBe(['next' => (string) $long->id, 'position' => 2, 'previous' => (string) $short->id, 'total' => 3]);
});

it('says nothing of a query that is no list\'s', function (string $list) {
    $course = course(academy('chief'));

    expect(beside($course, $list))->toBeNull();
})->with(['lens=none', 'lens[]=open-courses', fn (): string => str_repeat('a&', 2_000)]);

it('keeps the list through a save, and leaves the neighbours out of a page opened from elsewhere', function () {
    $course = course(academy('chief'));

    teach("courses/{$course->id}?list=sort%3Dtitle", ['title' => 'Saved'], 'patch')->assertRedirect("/academy/forge/courses/{$course->id}/edit?list=sort%3Dtitle");
    expect(propsOf(get("/academy/forge/courses/{$course->id}/edit"), 'ResourcesEditProps'))->not->toHaveKey('recordNavigation');
});

it('keeps the place of a record that left a list by days', function () {
    tableOfCourses(fn (Columns $course): Table => Table::make([TextColumn::make($course->title)->searchable()->sortable()])->groups([Group::date($course->created_at)->descending()]));
    $forge = academy('chief');
    $on = fn (string $title, string $day): Course => tap(course($forge, $title), fn (Course $course) => $course->forceFill(['created_at' => $day])->save());
    [$old, $left, $new] = [$on('Rust 1', '2026-03-01 09:00:00'), $on('Go', '2026-03-02 09:00:00'), $on('Rust 3', '2026-03-03 09:00:00')];

    expect(beside($left, 'group=-created_at&search=Rust'))->toBe(['next' => (string) $old->id, 'position' => null, 'previous' => (string) $new->id, 'total' => 2]);
});

it('finds the record in the order of a grouped list', function () {
    tableOfCourses(fn (Columns $course): Table => Table::make([TextColumn::make($course->title)->sortable()])->groups([Group::make($course->stage)]));
    $forge = academy('chief');
    [$zig, $rust, $ada] = [course($forge, 'Zig', ['stage' => 'open']), course($forge, 'Rust', ['stage' => 'draft']), course($forge, 'Ada', ['stage' => 'open'])];

    expect(coursesOf('?group=stage&sort=title'))->toBe(['Rust', 'Ada', 'Zig'])
        ->and(beside($ada, 'group=stage&sort=title'))->toBe(['next' => (string) $zig->id, 'position' => 2, 'previous' => (string) $rust->id, 'total' => 3]);
});

it('counts no further than the table does', function (string $list) {
    app()->bind(CourseResource::class, fn () => new class extends CourseResource
    {
        public function table(Columns $course): Table
        {
            return Table::make([TextColumn::make($course->title)->searchable()])->countLimit(2);
        }

        public function lenses(Columns $course): array
        {
            return [Lens::make('by-length')->table(fn (): Table => $this->table($course))->queryUsing(fn (Builder $query) => $query->orderByRaw('length(title)'))];
        }
    });
    $forge = academy('chief');
    [$first, $second, $third] = [course($forge, 'C'), course($forge, 'Go'), course($forge, 'Rust')];

    expect(beside($second, $list))->toBe(['next' => (string) $third->id, 'position' => 2, 'previous' => (string) $first->id, 'total' => null])
        ->and(beside($third, $list))->toBe(['next' => null, 'position' => null, 'previous' => (string) $second->id, 'total' => null])
        ->and(beside($second, "{$list}&search=o"))->toBe(['next' => null, 'position' => 1, 'previous' => null, 'total' => 1]);
})->with(['by its columns' => '', 'as the host orders it' => 'lens=by-length']);
