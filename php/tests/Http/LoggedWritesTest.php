<?php

declare(strict_types=1);

use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Eloquent\Columns;
use Halogen\Events\RecordDeleted;
use Halogen\ResourceRelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\AcademyTestCase;
use Halogen\Tests\Fixtures\Academy\Course;
use Halogen\Tests\Fixtures\Academy\CourseResource;
use Halogen\Tests\Fixtures\Academy\LessonResource;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\Event;

use function Pest\Laravel\from;
use function Pest\Laravel\getJson;

uses(AcademyTestCase::class);

/**
 * Gives the courses writes of the host's own.
 *
 * @param  (Closure(Course): mixed)|null  $save
 * @param  (Closure(Course): bool)|null  $delete
 * @param  (Closure(Course): bool)|null  $button
 */
function reworked(?Closure $save = null, ?Closure $delete = null, ?Closure $button = null): void
{
    $resource = new class extends CourseResource
    {
        public ?Closure $save = null;

        public ?Closure $delete = null;

        public ?Closure $button = null;

        public int $saves = 0;

        public function saveRecord(Model $course): void
        {
            $this->saves++;
            $this->save === null ? parent::saveRecord($course) : ($this->save)($course);
        }

        public function deleteRecord(Model $course): bool
        {
            return $this->delete === null ? parent::deleteRecord($course) : (bool) ($this->delete)($course);
        }

        public function recordSubNavigation(): array
        {
            return [];
        }

        public function relationManagers(): array
        {
            return [ResourceRelationManager::make(LessonResource::class)];
        }

        public function editHeaderActions(Columns $course): array
        {
            return [];
        }

        public function table(Columns $course): Table
        {
            $delete = DeleteAction::make();

            return Table::make([TextColumn::make($course->title)])
                ->recordActions([EditAction::make(), $this->button === null ? $delete : $delete->deleteUsing($this->button)])
                ->toolbarActions([DeleteBulkAction::make()]);
        }
    };
    [$resource->save, $resource->delete, $resource->button] = [$save, $delete, $button];
    app()->instance(CourseResource::class, $resource);
}

/** @return list<array{string, array<string, array{mixed, mixed}>}> The event of each entry, with what each field held and holds. */
function loggedChanges(): array
{
    return array_values(ActivityLogEntry::query()->orderBy('id')->get()->map(fn (ActivityLogEntry $entry): array => [
        $entry->event,
        array_column(array_map(fn (array $change): array => [$change['field'], [$change['old'], $change['new']]], $entry->changes), 1, 0),
    ])->all());
}

it('logs a save of the host\'s once, with what the database holds after it', function (Closure $save) {
    $course = course(academy());
    reworked($save);

    teach("courses/{$course->id}", ['title' => 'Crabs', 'stage' => 'draft'], 'patch')->assertSessionHasNoErrors();

    expect($course->refresh()->title)->toBe('CRABS')->and(loggedChanges())->toBe([['updated', ['title' => ['Rust', 'CRABS']]]]);
})->with([
    'on the record' => [fn (Course $course) => $course->update(['title' => strtoupper($course->title)])],
    'in two saves' => [function (Course $course) {
        $course->saveOrFail();
        $course->update(['title' => strtoupper($course->title)]);
    }],
    'through a query' => [fn (Course $course) => Course::query()->whereKey($course->id)->update(['title' => strtoupper($course->title)])],
    'behind a record that is saved' => [function (Course $course) {
        $course->saveOrFail();
        Course::query()->whereKey($course->id)->update(['title' => strtoupper($course->title)]);
    }],
]);

it('logs nothing of a save of the host\'s that writes nothing', function () {
    $course = course(academy());
    reworked(fn () => null);
    teach("courses/{$course->id}", ['title' => 'Crabs', 'stage' => 'draft'], 'patch')->assertSessionHasNoErrors();

    expect(loggedChanges())->toBe([])->and($course->refresh()->title)->toBe('Rust');
});

it('logs a delete that keeps the row as the change that it is', function (Closure $erase, string $from) {
    Event::fake([RecordDeleted::class]);
    $course = course(academy());
    $from === 'button' ? reworked(button: $erase) : reworked(delete: $erase);

    $from === 'toolbar'
        ? teach('courses/bulk-actions/delete', ['keys' => [(string) $course->id], 'input' => []])
        : teach("courses/{$course->id}/actions/delete");

    expect($course->refresh()->only('title', 'deleted_at'))->toBe(['title' => 'Withdrawn', 'deleted_at' => null])
        ->and(loggedChanges())->toBe([[$from === 'toolbar' ? 'delete' : 'updated', ['title' => ['Rust', 'Withdrawn']]]])
        // Nothing is in the trash to give back.
        ->and(data_get(toasted(), 'actions'))->toBeNull();
    Event::assertDispatchedOnce(RecordDeleted::class);
})->with([
    'on the record' => [fn (Course $course): bool => $course->update(['title' => 'Withdrawn'])],
    'through a query' => [fn (Course $course): bool => (bool) Course::query()->whereKey($course->id)->update(['title' => 'Withdrawn'])],
])->with(['row', 'toolbar', 'button']);

it('logs a delete of the host\'s that takes the row away as a deletion', function (Closure $delete, bool $isInTrash) {
    $course = course(academy());
    reworked(delete: $delete);
    teach("courses/{$course->id}/actions/delete");

    expect(Course::withTrashed()->whereKey($course->id)->exists())->toBe($isInTrash)
        ->and(loggedChanges())->toHaveCount(1)
        ->and(loggedChanges()[0][0])->toBe('deleted')
        ->and(loggedChanges()[0][1]['title'])->toBe(['Rust', null])
        ->and(data_get(toasted(), 'actions') !== null)->toBe($isInTrash);
})->with([
    'into the trash' => [fn (Course $course): bool => $course->delete() === true, true],
    'into the trash through a query' => [fn (Course $course): bool => (bool) Course::query()->whereKey($course->id)->update(['deleted_at' => Date::now()]), true],
    'for good through a query' => [fn (Course $course): bool => (bool) Course::query()->whereKey($course->id)->forceDelete(), false],
]);

it('restores earlier values through the write of the resource', function () {
    $course = course(academy());
    reworked(fn (Course $course) => Course::query()->whereKey($course->id)->update(['title' => trim($course->title).'!']));
    teach("courses/{$course->id}", ['title' => 'Crabs', 'stage' => 'draft'], 'patch')->assertSessionHasNoErrors();
    $entry = ActivityLogEntry::query()->sole()->id;

    from('/')->post("/academy/forge/courses/{$course->id}/activity/{$entry}/restore", ['fields' => ['title']])->assertRedirect();

    expect($course->refresh()->title)->toBe('Rust!')
        ->and(data_get(app(CourseResource::class), 'saves'))->toBe(2)
        ->and(loggedChanges())->toBe([['updated', ['title' => ['Rust', 'Crabs!']]], ['values_restored', ['title' => ['Crabs!', 'Rust!']]]])
        ->and(ActivityLogEntry::query()->orderByDesc('id')->value('restored_from'))->toBe($entry);
});

it('logs the writes of a nested manager as those of the nested list', function () {
    $course = course(academy());
    reworked();
    foreach (['relations/lessons', 'lessons'] as $list) {
        teach("courses/{$course->id}/{$list}", ['title' => 'Traits', 'slug' => 'traits'])->assertSessionHasNoErrors();
        teach("courses/{$course->id}/{$list}/traits", ['title' => 'Macros', 'slug' => 'traits'], 'patch')->assertSessionHasNoErrors();
        teach("courses/{$course->id}/{$list}/traits/actions/delete");
    }

    $path = 'courses/lessons';
    $logged = array_map(fn (array $entry): array => [$entry[0], $entry[1]], writes());
    expect($logged)->toBe([['created', $path], ['updated', $path], ['deleted', $path], ['created', $path], ['updated', $path], ['deleted', $path]])
        ->and(array_slice(loggedChanges(), 0, 3))->toEqual(array_slice(loggedChanges(), 3));
});

it('finds and lists a record that belongs to one in the trash, and none under a parent there', function () {
    $forge = academy('chief');
    [$open, $gone] = [course($forge), course($forge, 'Zig')];
    foreach ([[$open, 'own'], [$gone, 'lost']] as [$parent, $slug]) {
        lesson($parent, $slug, ['companion_id' => $gone->id]);
        teach("courses/{$parent->id}/lessons/{$slug}", ['title' => 'Why', 'slug' => $slug, 'companion_id' => (string) $gone->id], 'patch')->assertSessionHasNoErrors();
    }
    $gone->delete();

    $url = "/academy/forge/courses/{$open->id}/lessons/own";
    $results = getJson('/academy/forge/global-search?search=Why')->assertOk()->json();
    $page = activity(panel: 'academy/forge');
    expect(data_get($results, '*.results.*.url'))->toBe(["http://localhost{$url}"])
        ->and(data_get($results, '*.results.*.title'))->toBe(['Why'])
        ->and(array_values((array) $page['recordUrls']))->toBe([$url]);
});
