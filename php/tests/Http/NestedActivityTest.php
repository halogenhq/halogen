<?php

declare(strict_types=1);

use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Tests\AcademyTestCase;
use Halogen\Tests\Fixtures\Academy\Course;
use Halogen\Tests\Fixtures\Academy\Exercise;
use Illuminate\Support\Facades\Session;

use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;

uses(AcademyTestCase::class);

/** @return list<array{string, string|null, string|null}> The event, the resource and the record's key of each entry. */
function writes(): array
{
    return array_values(ActivityLogEntry::query()->orderBy('id')->get()->map(fn (ActivityLogEntry $entry): array => [$entry->event, $entry->resource, $entry->record_key])->all());
}

/** @return list<string> The titles that the palette finds, with where they lead. */
function leads(string $search): array
{
    /** @var list<string> */
    return data_get(getJson('/academy/forge/global-search?'.http_build_query(['search' => $search]))->assertOk()->json(), '*.results.*.url');
}

it('logs the trash of a nested record as its other writes', function () {
    $course = course(academy('chief'));
    $exercise = exercise($course);
    $id = (string) $exercise->id;
    $list = "courses/{$course->id}/exercises";

    teach("{$list}/{$id}", ['title' => 'Chords'], 'patch');
    Session::forget('inertia.flash_data');
    teach("{$list}/{$id}/actions/delete");
    from('/')->post(offeredByToast('restore'))->assertRedirect();
    $exercise->refresh()->delete();
    teach("{$list}/bulk-actions/restore?filter[trashed]=1", ['keys' => [$id], 'input' => []]);
    $exercise->refresh()->delete();
    teach("{$list}/{$id}/actions/force-delete");

    $path = 'courses/exercises';
    expect(writes())->toBe([['updated', $path, $id], ['deleted', $path, $id], ['restore', $path, $id], ['restore', $path, $id], ['force-delete', $path, $id]])
        ->and(ActivityLogEntry::query()->whereNotNull('batch')->pluck('event')->all())->toBe(['restore']);
});

it('logs what an undo gives back', function () {
    $course = course(academy());
    teach("courses/{$course->id}/actions/open");
    from('/')->post(offeredByToast('undo'))->assertRedirect();

    expect(array_column(writes(), 0))->toBe(['open', 'updated']);
});

it('logs a bulk delete and its undo for each record', function () {
    $forge = academy();
    $keys = [(string) course($forge, 'One')->id, (string) course($forge, 'Two')->id];
    teach('courses/bulk-actions/delete', ['keys' => $keys, 'input' => []]);
    $url = data_get(toasted(), 'actions.0.runUrl');
    assert(is_string($url));
    from('/')->post($url)->assertRedirect();

    expect(writes())->toBe([['delete', 'courses', $keys[0]], ['delete', 'courses', $keys[1]], ['restore', 'courses', $keys[0]], ['restore', 'courses', $keys[1]]]);
});

it('logs the submit of a page of a record', function () {
    $course = course(academy());
    teach("courses/{$course->id}/invite", ['title' => 'Rust, again', 'invite_code' => 'crab'], 'patch')->assertSessionHasNoErrors();

    $entry = ActivityLogEntry::query()->sole();
    expect([$entry->event, $entry->resource, $entry->record_key])->toBe(['updated', 'courses', (string) $course->id])
        ->and(array_column($entry->changes, 'field'))->toBe(['title'])
        ->and(json_encode($entry->changes))->not->toContain('crab');
});

it('restores a nested record under its own parent alone, and none in the trash', function () {
    $forge = academy('chief');
    [$course, $other] = [course($forge), course($forge, 'Go')];
    $lesson = lesson($course);
    teach("courses/{$course->id}/lessons/{$lesson->slug}", ['title' => 'Rubbish', 'slug' => $lesson->slug], 'patch')->assertSessionHasNoErrors();
    $entry = ActivityLogEntry::query()->sole()->id;
    $of = fn (Course $parent): string => "/academy/forge/courses/{$parent->id}/lessons/{$lesson->slug}/activity/{$entry}/restore";

    getJson($of($other))->assertNotFound();
    from('/')->postJson($of($other), ['fields' => ['title']])->assertNotFound();
    $course->delete();
    from('/')->postJson($of($course), ['fields' => ['title']])->assertNotFound();
    $course->restore();
    expect($lesson->refresh()->title)->toBe('Rubbish');
    from('/')->post($of($course), ['fields' => ['title']])->assertRedirect();
    expect($lesson->refresh()->title)->not->toBe('Rubbish');

    teach("courses/{$course->id}", ['title' => 'Crabs', 'stage' => 'draft'], 'patch')->assertSessionHasNoErrors();
    $entry = ActivityLogEntry::query()->where('resource', 'courses')->sole()->id;
    $course->refresh()->delete();
    from('/')->postJson("/academy/forge/courses/{$course->id}/activity/{$entry}/restore", ['fields' => ['title']])->assertNotFound();
    expect($course->refresh()->title)->toBe('Crabs');
});

it('finds a nested record where the user may view its parent, and leads there under it', function () {
    $forge = academy();
    [$open, $secret] = [course($forge), course($forge, 'Go', ['secret' => true])];
    [$own, $hidden, $lost] = [lesson($open, 'why'), lesson($secret, 'why-not'), lesson($gone = course($forge, 'Zig'), 'why-zig')];
    foreach ([$own, $hidden, $lost] as $lesson) {
        $lesson->update(['title' => 'Why']);
    }
    $gone->delete();

    expect(leads('Why'))->toBe(["http://localhost/academy/forge/courses/{$open->id}/lessons/why"]);
    get("/academy/forge/courses/{$open->id}/lessons/why")->assertOk();
    become('chief');
    expect(leads('Why'))->toEqualCanonicalizing(["http://localhost/academy/forge/courses/{$open->id}/lessons/why", "http://localhost/academy/forge/courses/{$secret->id}/lessons/why-not"])
        // No lens finds its resource's records again.
        ->and(leads('Rust'))->toHaveCount(1);
});

it('lists the entries of nested and of deleted records to who may see them', function () {
    $forge = academy('chief');
    [$open, $secret] = [course($forge), course($forge, 'Go', ['secret' => true])];
    foreach ([$open, $secret] as $course) {
        $exercise = exercise($course);
        teach("courses/{$course->id}/exercises/{$exercise->id}", ['title' => 'Chords'], 'patch');
    }
    $seen = function (): array {
        $page = activity(panel: 'academy/forge');

        return array_map(null, (array) data_get($page, 'records.data.*.event'), array_values((array) $page['recordUrls']));
    };
    $of = fn (Course $course): string => "/academy/forge/courses/{$course->id}/exercises/".Exercise::query()->where('course_id', $course->id)->sole()->id;

    expect($seen())->toBe([['updated', $of($secret)], ['updated', $of($open)]]);
    become('editor');
    expect($seen())->toBe([['updated', $of($open)]]);

    teach("courses/{$open->id}/actions/delete");
    // What is under a parent in the trash is out of reach, as its pages are.
    expect($seen())->toBe([['deleted', "/academy/forge/courses/{$open->id}"]]);
    get("/academy/forge/courses/{$open->id}")->assertOk();
});
