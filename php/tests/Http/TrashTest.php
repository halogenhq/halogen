<?php

declare(strict_types=1);

use Halogen\Action\DeleteAction;
use Halogen\Action\RestoreAction;
use Halogen\Eloquent\Columns;
use Halogen\Events\FilesNotDeleted;
use Halogen\Events\RecordDeleted;
use Halogen\Events\RecordUpdated;
use Halogen\Table\Board;
use Halogen\Table\Table;
use Halogen\Table\TextInputColumn;
use Halogen\Table\TrashedFilter;
use Halogen\Tests\AcademyTestCase;
use Halogen\Tests\Fixtures\Academy\Course;
use Halogen\Tests\Fixtures\Academy\CourseResource;
use Halogen\Tests\Fixtures\Academy\Lesson;
use Halogen\Tests\Fixtures\Academy\Open;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\Fixtures\Newsroom\TagResource;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Filesystem\FilesystemAdapter;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Schema;
use Illuminate\Support\Facades\Session;
use Illuminate\Support\Facades\Storage;
use PHPUnit\Framework\AssertionFailedError;

use function Pest\Laravel\delete;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;
use function Pest\Laravel\travel;

uses(AcademyTestCase::class);

it('leaves the deleted records out of the list until its filter asks for them', function () {
    $forge = academy('chief');
    course($forge, 'Kept');
    $gone = trashed($forge, 'Gone');
    trashed(publication('elsewhere'), 'Theirs');

    expect(coursesOf())->toBe(['Kept'])
        ->and(coursesOf('?filter[trashed]=1'))->toBe(['Kept', 'Gone'])
        ->and(coursesOf('?filter[trashed]=0'))->toBe(['Gone'])
        ->and(coursesOf('?filter[trashed]=false'))->toBe(['Gone'])
        ->and(coursesOf('?filter[trashed]=maybe'))->toBe(['Kept'])
        ->and(data_get(courses('?filter[trashed]=0'), 'query.filters'))->toBe(['trashed' => '0']);

    $props = courses('?filter[trashed]=0');
    expect(array_keys((array) data_get($props, "recordActions.{$gone->id}")))->toBe(['edit', 'open', 'close', 'force-delete'])
        ->and(data_get($props, "bulkActions.{$gone->id}"))->toBe(['open-selected', 'restore', 'force-delete'])
        ->and(data_get($props, "can.{$gone->id}"))->toBe(['view', 'update']);
});

it('asks nothing before a delete that the user may take back', function () {
    academy();

    expect(data_get(courses(), 'resource.table.recordActions.4'))->toMatchArray(['name' => 'delete', 'requiresConfirmation' => false])
        ->and(data_get(courses(), 'resource.table.recordActions.5'))->toMatchArray(['name' => 'force-delete', 'requiresConfirmation' => true]);
});

it('restores a deleted record from its toast', function () {
    Event::fake([RecordDeleted::class, RecordUpdated::class]);
    $course = course(academy());

    teach("courses/{$course->id}/actions/delete")->assertRedirect('/academy/forge/courses');
    expect(Course::query()->count())->toBe(0);
    $url = offeredByToast('restore');
    expect($url)->toBe("http://localhost/academy/forge/courses/{$course->id}/actions/restore");
    Event::assertDispatched(RecordDeleted::class);

    from('/academy/forge/courses')->post($url)->assertRedirect('/academy/forge/courses');
    expect(toasted())->toBe(['status' => 'success', 'title' => 'Course restored', 'body' => 'Rust'])->and(Course::query()->count())->toBe(1);
    Event::assertDispatched(RecordUpdated::class, fn (RecordUpdated $event): bool => array_key_exists('deleted_at', $event->changes) && $event->changes['deleted_at'] === null);
});

it('offers no restore to a user whose policy refuses it', function () {
    $course = course(academy('intern'));

    teach("courses/{$course->id}/actions/delete");
    expect(toasted())->toBe(['status' => 'success', 'title' => 'Course deleted', 'body' => 'Rust']);
    teach("courses/{$course->id}/actions/restore")->assertForbidden();
    expect($course->refresh()->trashed())->toBeTrue();
});

it('deletes a record for good from the trash alone', function () {
    $forge = academy('chief');
    Storage::disk('local')->put($cover = 'covers/'.str_repeat('a', 40).'.png', 'cover');
    $course = course($forge, attributes: ['cover' => $cover]);

    teach("courses/{$course->id}/actions/force-delete")->assertForbidden();
    teach("courses/{$course->id}/actions/restore")->assertForbidden();
    teach("courses/{$course->id}/actions/delete");
    // The trash still holds its file.
    Storage::disk('local')->assertExists($cover);
    teach("courses/{$course->id}/actions/delete")->assertForbidden();
    Session::forget('inertia.flash_data');

    teach("courses/{$course->id}/actions/force-delete")->assertRedirect('/academy/forge/courses');
    expect(toasted()['title'])->toBe('Course deleted permanently')->and(Course::withTrashed()->count())->toBe(0);
    Storage::disk('local')->assertMissing($cover);
});

it('deletes for good for those whom the policy lets alone', function () {
    $course = trashed(academy());

    teach("courses/{$course->id}/actions/force-delete")->assertForbidden();
    teach('courses/bulk-actions/force-delete?filter[trashed]=0', ['keys' => [(string) $course->id], 'input' => []]);
    expect(toasted())->toMatchArray(['status' => 'danger'])->and(Course::withTrashed()->count())->toBe(1);
});

it('keeps a record that another one needs', function () {
    Schema::enableForeignKeyConstraints();
    $course = course(academy('chief'));
    Lesson::query()->create(['course_id' => $course->id, 'slug' => 'intro', 'title' => 'Intro']);
    $course->delete();

    teach("courses/{$course->id}/actions/force-delete")->assertRedirect();
    expect(toasted())->toMatchArray(['status' => 'danger'])->and(Course::withTrashed()->count())->toBe(1);
});

it('reaches the trash of its own tenant alone', function () {
    academy('chief');
    $theirs = trashed(Publication::query()->where('slug', 'anvil')->sole(), 'Theirs');

    teach("courses/{$theirs->id}/actions/restore")->assertNotFound();
    teach("courses/{$theirs->id}/actions/force-delete")->assertNotFound();
    get("/academy/forge/courses/{$theirs->id}/edit")->assertNotFound();
    teach('courses/bulk-actions/restore', ['keys' => [(string) $theirs->id], 'input' => []]);
    expect(toasted())->toMatchArray(['status' => 'danger'])->and($theirs->refresh()->trashed())->toBeTrue();
});

it('runs on the selected records that are where the action takes them from', function () {
    $forge = academy('chief');
    [$kept, $one, $two] = [course($forge, 'Kept'), trashed($forge, 'One'), trashed($forge, 'Two')];

    teach('courses/bulk-actions/restore', ['keys' => array_map(strval(...), [$kept->id, $one->id]), 'input' => []]);
    expect(toasted())->toMatchArray(['status' => 'warning'])->and(coursesOf())->toBe(['Kept', 'One']);
    teach('courses/bulk-actions/force-delete?filter[trashed]=1', ['all' => true, 'input' => []]);
    expect(Course::withTrashed()->pluck('title')->all())->toBe(['Kept', 'One'])->and($two->newQueryWithoutScopes()->find($two->id))->toBeNull();
});

it('takes a bulk delete back in one step', function () {
    $forge = academy();
    [$one, $two] = [course($forge, 'One'), course($forge, 'Two')];

    teach('courses/bulk-actions/delete', ['keys' => [(string) $one->id, (string) $two->id], 'input' => []]);
    $toast = toasted();
    expect(coursesOf())->toBe([])->and(data_get($toast, 'actions.0'))->toMatchArray(['name' => 'undo', 'label' => 'Restore']);
    $url = data_get($toast, 'actions.0.runUrl');
    assert(is_string($url));

    from('/academy/forge/courses')->post($url)->assertRedirect('/academy/forge/courses');
    expect(toasted())->toBe(['status' => 'success', 'title' => 'Undone'])->and(coursesOf())->toBe(['One', 'Two']);
    from('/academy/forge/courses')->post($url)->assertNotFound();
});

it('gives a record back what an undoable run changed', function () {
    Event::fake([RecordUpdated::class]);
    $course = course(academy());

    teach("courses/{$course->id}/actions/open");
    $url = offeredByToast('undo');
    expect($url)->toStartWith('http://localhost/academy/forge/courses/undo/')->and($course->refresh()->stage)->toBe('open');

    from('/academy/forge/courses')->post($url)->assertRedirect('/academy/forge/courses');
    expect(toasted())->toBe(['status' => 'success', 'title' => 'Change undone', 'body' => 'Rust'])
        // What the model hides is kept nowhere, so nothing gives it back.
        ->and([$course->refresh()->stage, $course->invite_code])->toBe(['draft', 'secret-code']);
    Event::assertDispatched(RecordUpdated::class, fn (RecordUpdated $event): bool => $event->changes['stage'] === 'draft');
    from('/academy/forge/courses')->post($url)->assertNotFound();
});

it('keeps what changed since the run', function () {
    $forge = academy();
    [$one, $two] = [course($forge, 'One'), course($forge, 'Two')];
    teach('courses/bulk-actions/open-selected', ['keys' => [(string) $one->id, (string) $two->id], 'input' => []]);
    $url = offeredByToast('undo', stays: false);
    $two->refresh()->update(['title' => 'Two, again']);

    from('/academy/forge/courses')->post($url);
    expect(toasted())->toBe(['status' => 'warning', 'title' => 'Undone', 'body' => '1 course changed since and was kept.'])
        ->and([$one->refresh()->stage, $two->refresh()->stage])->toBe(['draft', 'open']);
});

it('asks the policy again before it undoes', function () {
    $course = course(academy());
    teach("courses/{$course->id}/actions/open");
    $url = offeredByToast('undo');
    become('proofreader');

    from('/academy/forge/courses')->post($url);
    expect(toasted())->toMatchArray(['status' => 'danger', 'title' => 'Nothing undone', 'body' => 'You may no longer change 1 course, so it was kept.'])
        ->and($course->refresh()->stage)->toBe('open');
});

it('undoes for the user who ran the action, in its tenant and in its time', function () {
    $course = course(academy());
    $owner = Editor::query()->sole();
    $run = function () use ($course): string {
        $course->refresh()->update(['stage' => 'draft']);
        teach("courses/{$course->id}/actions/open");

        return offeredByToast('undo');
    };

    $url = $run();
    from('/academy/anvil/courses')->post(str_replace('/forge/', '/anvil/', $url))->assertNotFound();
    switchTo(editor(...Publication::query()->get()->all()));
    from('/academy/forge/courses')->post($url)->assertNotFound();
    switchTo($owner);
    // Neither spent it.
    from('/academy/forge/courses')->post($url)->assertRedirect();
    expect($course->refresh()->stage)->toBe('draft');
    Session::forget('inertia.flash_data');

    $url = $run();
    delete($url)->assertNoContent();
    from('/academy/forge/courses')->post($url)->assertNotFound();
    $url = $run();
    travel(11)->minutes();
    from('/academy/forge/courses')->post($url)->assertNotFound();
    expect($course->refresh()->stage)->toBe('open');
});

it('gives the undo back where it failed whole', function () {
    config(['app.debug' => false]);
    $course = course(academy());
    teach("courses/{$course->id}/actions/open");
    $url = offeredByToast('undo');
    Course::saving(fn () => throw new RuntimeException('The disk is full.'));

    from('/academy/forge/courses')->postJson($url)->assertStatus(500)->assertHeader('Halogen-Undo', 'kept');
    Course::flushEventListeners();
    from('/academy/forge/courses')->post($url)->assertRedirect();
    expect($course->refresh()->stage)->toBe('draft');
});

it('offers the action that takes a run back where the user may run it', function (string $role, bool $isOffered) {
    $course = course(academy($role));

    teach("courses/{$course->id}/actions/close");
    $toast = toasted();
    expect($toast['title'])->toBe('Closed.')->and(data_get($toast, 'actions.0.runUrl'))->toBe($isOffered ? "http://localhost/academy/forge/courses/{$course->id}/actions/reopen" : null);
})->with([['chief', true], ['editor', false]]);

describe('the hooks of the trash', function () {
    beforeEach(function () {
        app()->instance(CourseResource::class, new class extends CourseResource
        {
            /** @var list<string> */
            public array $calls = [];

            public function beforeDelete(Model $course): void
            {
                $this->calls[] = "beforeDelete {$course->title}";
            }

            public function beforeRestore(Model $course): void
            {
                $this->calls[] = "beforeRestore {$course->title}";
                $course->newQuery()->withTrashed()->whereKey($course->id)->update(['stage' => 'open']);
            }

            /** Refuses once the record is out of the trash, so that the restore itself has to go back too. */
            public function afterRestore(Model $course): void
            {
                abort_if($course->newQuery()->count() > 1, 409, 'The room is taken.');
                $this->calls[] = "afterRestore {$course->title}";
            }

            public function beforeForceDelete(Model $course): void
            {
                abort_if($course->title === 'Kept', 409, 'This course stays on file.');
                $this->calls[] = "beforeForceDelete {$course->title}";
            }

            public function afterForceDelete(Model $course): void
            {
                $this->calls[] = "afterForceDelete {$course->title} ".($course->exists ? 'kept' : 'gone');
            }
        });
    });
    $calls = fn (): mixed => data_get(app(CourseResource::class), 'calls');

    it('refuses a restore with its message, and leaves nothing written', function () use ($calls) {
        $forge = academy('chief');
        [$one, $two] = [course($forge, 'One'), course($forge, 'Two')];
        $keys = [(string) $one->id, (string) $two->id];
        $refused = fn () => expect($two->refresh()->trashed())->toBeTrue()->and($two->stage)->toBe('draft');

        teach('courses/bulk-actions/delete', ['keys' => $keys, 'input' => []]);
        from('/academy/forge/courses')->post(offeredByToast('undo'));
        expect(toasted())->toBe(['status' => 'warning', 'title' => 'Undone', 'body' => 'The room is taken.'])
            ->and($calls())->toBe(['beforeDelete One', 'beforeDelete Two', 'beforeRestore One', 'afterRestore One', 'beforeRestore Two'])
            ->and($one->refresh()->trashed())->toBeFalse()->and($one->stage)->toBe('open');
        $refused();

        teach("courses/{$two->id}/actions/restore")->assertRedirect();
        expect(toasted())->toMatchArray(['status' => 'danger', 'title' => 'The room is taken.']);
        $refused();
        teach('courses/bulk-actions/restore', ['keys' => [(string) $two->id], 'input' => []]);
        $toast = toasted();
        expect($toast['status'])->toBe('danger')->and(textOf($toast['body'] ?? null))->toContain('The room is taken.');
        $refused();
    });

    it('runs its own around a delete for good', function () use ($calls) {
        $forge = academy('chief');
        [$kept, $gone] = [trashed($forge, 'Kept'), trashed($forge, 'Gone')];

        teach("courses/{$kept->id}/actions/force-delete")->assertRedirect();
        expect(toasted())->toMatchArray(['status' => 'danger', 'title' => 'This course stays on file.']);
        teach('courses/bulk-actions/force-delete?filter[trashed]=0', ['keys' => [(string) $kept->id, (string) $gone->id], 'input' => []]);

        expect($calls())->toBe(['beforeForceDelete Gone', 'afterForceDelete Gone gone'])->and(Course::withTrashed()->pluck('title')->all())->toBe(['Kept']);
    });
});

it('refuses a hook of the trash of a model that has none', function () {
    $tags = new class extends TagResource
    {
        public function afterRestore(Model $tag): void {}
    };

    expect(faults([$tags]))->toContain('has a hook of its trash, but keeps none: use SoftDeletes on the model');
});

it('refuses the trash of a model that has none', function () {
    $tags = new class extends TagResource
    {
        public function table(Columns $tag): Table
        {
            return Table::make([])->filters([TrashedFilter::make()])->recordActions([DeleteAction::make(), RestoreAction::make()]);
        }
    };

    expect(substr_count(faults([$tags]), 'keeps no deleted record. Use SoftDeletes on the model.'))->toBe(2);
});

describe('the cells of a list with the trash', function () {
    beforeEach(function () {
        tableOfCourses(fn (Columns $course): Table => Table::make([TextInputColumn::make($course->title)])->filters([TrashedFilter::make()])->recordActions([Open::class])
            ->defaultSort($course->position)->withoutPagination()->reorderable($course->position)->board(Board::make($course->title)->columns(['Rust' => 'Rust', 'Go' => 'Go'])));
    });

    it('writes one and moves a card of a trashed record as its edit page does, and orders none', function () {
        $forge = academy('chief');
        [$kept, $gone] = [course($forge, 'Kept', ['position' => 1]), trashed($forge)];
        $path = "courses/{$gone->id}/columns/title";

        teach("{$path}?filter[trashed]=0", ['value' => 'Zig'], 'patch')->assertRedirect();
        expect($gone->refresh()->title)->toBe('Zig');
        teach("{$path}?layout=board&filter[trashed]=0", ['value' => 'Go'], 'patch')->assertRedirect();
        expect($gone->refresh()->only('title', 'position'))->toBe(['title' => 'Go', 'position' => 0])->and($gone->trashed())->toBeTrue();

        teach('courses/reorderings', ['keys' => [(string) $gone->id, (string) $kept->id]])->assertNotFound();
        expect([$gone->refresh()->position, $kept->refresh()->position])->toBe([0, 1]);

        become('proofreader');
        teach($path, ['value' => 'Rust'], 'patch')->assertForbidden();
        expect($gone->refresh()->title)->toBe('Go');
    });

    it('keeps what a cell wrote after the run that an undo takes back', function () {
        $course = course(academy());
        teach("courses/{$course->id}/actions/open");
        $url = offeredByToast('undo');
        teach("courses/{$course->id}/columns/title", ['value' => 'Go'], 'patch')->assertRedirect();
        expect(data_get(toasted(), 'actions.*.name'))->toBe(['view']);

        from('/academy/forge/courses')->post($url);
        expect($course->refresh()->only('title', 'stage'))->toBe(['title' => 'Go', 'stage' => 'open']);
    });
});

it('tells of the files that a delete for good left on their disk', function () {
    Event::fake([FilesNotDeleted::class]);
    $course = trashed(academy('chief'));
    $cover = 'covers/'.str_repeat('a', 40).'.png';
    $course->forceFill(['cover' => $cover])->save();
    $disk = Storage::disk('local');
    $disk->put($cover, 'a');
    Storage::set('local', new class($disk->getDriver(), $disk->getAdapter(), $disk->getConfig()) extends FilesystemAdapter
    {
        /** @param string|list<string> $paths */
        public function delete($paths): bool
        {
            return false;
        }
    });

    teach("courses/{$course->id}/actions/force-delete");

    expect(Course::withTrashed()->count())->toBe(0);
    Event::assertDispatchedOnce(FilesNotDeleted::class);
    Event::assertDispatched(fn (FilesNotDeleted $event): bool => $event->resource === CourseResource::class && $event->record->is($course) && $event->actor === auth()->id() && $event->files === ['cover' => [$cover]]);
});

it('gives a test the buttons of a toast', function () {
    /** @var AcademyTestCase $this */
    $course = course($forge = academy());
    $courses = $this->panel('academy', tenant: $forge)->resource(CourseResource::class);

    $run = $courses->callAction(Open::class, $course)->assertNoToastAction('restore');
    expect($course->refresh()->stage)->toBe('open')->and(fn () => $run->toastActionUrl('restore'))->toThrow(AssertionFailedError::class, 'No toast offers [restore] among ["undo"].');
    post($run->undoUrl())->assertRedirect();
    expect($course->refresh()->stage)->toBe('draft');
    post($courses->callAction(DeleteAction::class, $course)->toastActionUrl('restore'))->assertRedirect();
    expect($course->refresh()->trashed())->toBeFalse();
});

it('leaves a record in the trash where an index refuses its restore', function () {
    DB::statement('create unique index courses_live_title on courses (title) where deleted_at is null');
    $forge = academy('chief');
    $gone = trashed($forge);
    course($forge);

    postJson("/academy/forge/courses/{$gone->id}/actions/restore")->assertConflict()->assertJsonPath('message', "These values can't be saved");
    expect($gone->refresh()->trashed())->toBeTrue();
})->skip(fn (): bool => in_array(DB::getDriverName(), ['mysql', 'mariadb'], true), 'MySQL has no index over a part of the rows.');
