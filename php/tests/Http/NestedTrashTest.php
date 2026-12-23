<?php

declare(strict_types=1);

use Halogen\Tests\AcademyTestCase;
use Halogen\Tests\Fixtures\Academy\Course;
use Halogen\Tests\Fixtures\Academy\Exercise;
use Illuminate\Support\Facades\Context;
use Illuminate\Support\Facades\Session;

use function Pest\Laravel\from;
use function Pest\Laravel\get;

uses(AcademyTestCase::class);

function exercise(Course $course, bool $isInTrash = false): Exercise
{
    $exercise = Exercise::query()->create(['course_id' => $course->id, 'title' => 'Scales']);
    if ($isInTrash) {
        $exercise->delete();
    }

    return $exercise;
}

it('keeps the trash of a parent under its own URL', function () {
    $forge = academy('chief');
    [$course, $other] = [course($forge), course($forge, 'Go')];
    [$own, $theirs] = [exercise($course, isInTrash: true), exercise($other, isInTrash: true)];

    expect(data_get(wire(propsOf(get("/academy/forge/courses/{$course->id}/exercises?filter[trashed]=1"), 'ResourcesIndexProps')), 'records.data.*.id'))->toBe([$own->id]);
    foreach (['restore', 'force-delete'] as $action) {
        from('/')->postJson("/academy/forge/courses/{$course->id}/exercises/{$theirs->id}/actions/{$action}")->assertNotFound();
        teach("courses/{$course->id}/exercises/bulk-actions/{$action}?filter[trashed]=1", ['keys' => [(string) $theirs->id], 'input' => []]);
        expect(toasted())->toMatchArray(['status' => 'danger']);
        Session::forget('inertia.flash_data');
    }
    expect($theirs->fresh()?->trashed())->toBeTrue();

    teach("courses/{$course->id}/exercises/{$own->id}/actions/restore")->assertRedirect();
    expect($own->fresh()?->trashed())->toBeFalse();
});

it('takes a delete back under its parent, and not once that is in the trash', function () {
    $course = course(academy());
    $exercise = exercise($course);

    teach("courses/{$course->id}/exercises/{$exercise->id}/actions/delete")->assertRedirect("/academy/forge/courses/{$course->id}/exercises");
    $url = offeredByToast('restore');
    expect($url)->toBe("http://localhost/academy/forge/courses/{$course->id}/exercises/{$exercise->id}/actions/restore");

    $course->delete();
    from('/')->postJson($url)->assertNotFound();
    $course->restore();
    from('/')->post($url)->assertRedirect();
    expect($exercise->fresh()?->trashed())->toBeFalse();
});

it('hands the inputs that no record holds to the resource, and leads a create where it says', function () {
    $course = course(academy());

    teach("courses/{$course->id}/exercises", ['title' => 'Scales', 'remind' => 'perhaps'])->assertSessionHasErrors('remind');
    expect(Context::get('reminded'))->toBeNull();
    teach("courses/{$course->id}/exercises", ['title' => 'Scales']);
    $exercise = Exercise::query()->sole();
    teach("courses/{$course->id}/exercises/{$exercise->id}", ['title' => 'Chords', 'remind' => false], 'patch');
    teach("courses/{$course->id}/exercises/{$exercise->id}", ['title' => 'Chords'], 'patch');

    expect(Context::get('reminded'))->toBe([['Scales', true, ['remind' => true]], ['Chords', false, ['remind' => false]]]);
    $created = teach("courses/{$course->id}/exercises", ['title' => 'Arpeggios']);
    expect(Exercise::query()->where('title', 'Arpeggios')->sole()->id)->toBe((int) basename((string) $created->headers->get('Location')));
    teach("courses/{$course->id}/exercises?_another=1", ['title' => 'Trills'])->assertRedirect("/academy/forge/courses/{$course->id}/exercises/create");
});
