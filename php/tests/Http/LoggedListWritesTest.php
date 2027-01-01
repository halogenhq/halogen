<?php

declare(strict_types=1);

use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Events\RecordUpdated;
use Halogen\Table\Board;
use Halogen\Table\Table;
use Halogen\Table\TextInputColumn;
use Halogen\Tests\AcademyTestCase;
use Halogen\Tests\Fixtures\Academy\Course;
use Halogen\Tests\Fixtures\Academy\CourseResource;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;

use function Pest\Laravel\from;

uses(AcademyTestCase::class);

/**
 * Lists the courses with cells, a board and an order of their own, and counts their saves in a column.
 *
 * @param  Closure(Course): mixed  $save
 */
function countedCourses(Closure $save): void
{
    $resource = new class extends CourseResource
    {
        public ?Closure $save = null;

        public int $saves = 0;

        public function version(Columns $course): Column
        {
            return $course->revision;
        }

        public function recordSubNavigation(): array
        {
            return [];
        }

        public function saveRecord(Model $course, array $inputs): void
        {
            $this->saves++;
            $this->save === null ? parent::saveRecord($course, $inputs) : ($this->save)($course);
        }

        public function table(Columns $course): Table
        {
            return Table::make([TextInputColumn::make($course->title)])->defaultSort($course->position)->withoutPagination()
                ->reorderable($course->position)->board(Board::make($course->title)->columns(['Rust' => 'Rust', 'Go' => 'Go']));
        }
    };
    $resource->save = $save;
    app()->instance(CourseResource::class, $resource);
}

dataset('saves of the host', [
    'on the record' => [fn (Course $course) => $course->forceFill(['stage' => 'edited'])->saveOrFail()],
    'through a query' => [fn (Course $course) => DB::table('courses')->where('id', $course->id)->update(['title' => $course->title, 'position' => $course->position, 'stage' => 'edited'])],
]);

it('writes a cell and moves a card through the save of the resource, once in the log and in the version', function (string $query, Closure $save) {
    countedCourses($save);
    $course = course(academy('chief'));
    Event::fake([RecordUpdated::class]);

    teach("courses/{$course->id}/columns/title{$query}", ['value' => 'Go'], 'patch', etag($course, 0))->assertRedirect()->assertSessionHasNoErrors();

    expect($course->refresh()->only('title', 'stage', 'revision'))->toBe(['title' => 'Go', 'stage' => 'edited', 'revision' => 1])
        ->and(data_get(app(CourseResource::class), 'saves'))->toBe(1)
        ->and(loggedChanges())->toBe([['updated', ['title' => ['Rust', 'Go'], 'stage' => ['draft', 'edited']]]]);
    Event::assertDispatchedOnce(RecordUpdated::class);

    // The version that the list showed is one save behind.
    teach("courses/{$course->id}/columns/title{$query}", ['value' => 'Rust'], 'patch', etag($course, 0))->assertRedirect();
    expect($course->refresh()->title)->toBe('Go')->and(loggedChanges())->toHaveCount(1);
})->with(['a cell' => '', 'a card' => '?layout=board'])->with('saves of the host');

it('orders the records through the save of the resource, and logs the one that moved', function (Closure $save) {
    countedCourses($save);
    $forge = academy('chief');
    [$one, $two, $three] = [course($forge, 'One', ['position' => 1]), course($forge, 'Two', ['position' => 2]), course($forge, 'Three', ['position' => 3])];
    Event::fake([RecordUpdated::class]);

    teach('courses/reorderings', ['keys' => [(string) $two->id, (string) $one->id, (string) $three->id], 'key' => (string) $one->id])->assertRedirect()->assertSessionHasNoErrors();

    expect(array_map(fn (Course $course): array => array_values($course->refresh()->only('position', 'revision', 'stage')), [$one, $two, $three]))
        ->toBe([[2, 1, 'edited'], [1, 1, 'edited'], [3, 0, 'draft']])
        ->and(data_get(app(CourseResource::class), 'saves'))->toBe(2)
        ->and(ActivityLogEntry::query()->sole()->only('event', 'record_key', 'batch', 'origin'))->toBe(['event' => 'reorder', 'record_key' => (string) $one->id, 'batch' => null, 'origin' => null]);
    Event::assertDispatchedTimes(RecordUpdated::class, 2);
})->with('saves of the host');

it('orders the records past the model where the resource saves as the panel does', function () {
    $course = new Columns(Course::class);
    CourseResource::$table = fn (): Table => Table::make([TextInputColumn::make($course->title)])->defaultSort($course->position)->withoutPagination()->reorderable($course->position);
    $forge = academy('chief');
    [$one, $two] = [course($forge, 'One', ['position' => 1]), course($forge, 'Two', ['position' => 2])];
    $time = $one->updated_at;
    Course::saving(fn () => throw new LogicException('An order is no save of the record.'));

    teach('courses/reorderings', ['keys' => [(string) $two->id, (string) $one->id]])->assertRedirect();
    teach('courses/reorderings', ['keys' => [(string) $two->id, (string) $one->id]])->assertRedirect();

    expect([$one->refresh()->position, $two->refresh()->position])->toBe([2, 1])
        ->and($one->updated_at)->toEqual($time)
        ->and(array_column(writes(), 0))->toBe(['reorder']);

    $page = activity(['filter' => ['event' => 'reorder']], 'academy/forge');
    expect(data_get($page, 'records.data.*.label'))->toBe(['Reordered']);
});

it('writes an order in one statement and logs one record, however many make room', function (int $count) {
    $course = new Columns(Course::class);
    CourseResource::$table = fn (): Table => Table::make([TextInputColumn::make($course->title)])->defaultSort($course->position)->withoutPagination()->reorderable($course->position);
    $forge = academy('chief');
    $keys = array_map(fn (int $at): string => (string) course($forge, "Course {$at}", ['position' => $at])->id, range(1, $count));
    $last = array_pop($keys);
    DB::enableQueryLog();

    teach('courses/reorderings', ['keys' => [$last, ...$keys], 'key' => $last])->assertRedirect();

    $written = array_filter(array_column(DB::getQueryLog(), 'query'), fn (string $sql): bool => preg_match('/^(insert|update)/', $sql) === 1);
    expect(Course::query()->orderBy('position')->get()->map(fn (Course $one): string => (string) $one->id)->all())->toBe([$last, ...$keys])
        ->and(ActivityLogEntry::query()->sole()->record_key)->toBe($last)->and($written)->toHaveCount(2);
})->with([3, 30]);

it('puts back what a cell wrote, over the version that the user saw', function () {
    countedCourses(fn (Course $course) => $course->saveOrFail());
    $course = course(academy());
    teach("courses/{$course->id}/columns/title", ['value' => 'Go'], 'patch', etag($course, 0))->assertSessionHasNoErrors();
    $entry = ActivityLogEntry::query()->sole()->id;
    $restore = fn (int $version) => from('/')->post("/academy/forge/courses/{$course->id}/activity/{$entry}/restore", ['fields' => ['title']], ['If-Match' => etag($course, $version)])->assertRedirect();

    $restore(0);
    expect($course->refresh()->title)->toBe('Go');
    $restore(1);
    expect($course->refresh()->only('title', 'revision'))->toBe(['title' => 'Rust', 'revision' => 2])
        ->and(data_get(app(CourseResource::class), 'saves'))->toBe(2)
        ->and(loggedChanges()[1])->toBe(['values_restored', ['title' => ['Go', 'Rust']]]);
});
