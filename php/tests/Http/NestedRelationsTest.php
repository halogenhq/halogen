<?php

declare(strict_types=1);

use Halogen\Tests\AcademyTestCase;
use Halogen\Tests\Fixtures\Academy\Course;
use Halogen\Tests\Fixtures\Academy\Lesson;
use Halogen\Tests\Fixtures\Academy\Recording;
use Halogen\Tests\Fixtures\Academy\StudioPanelProvider;
use Halogen\Tests\Fixtures\Newsroom\Publication;

use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\postJson;

uses(AcademyTestCase::class);

const STUDIO = '/studio/forge/recordings';

/** @return array{Course, Lesson, list<Lesson>} A course, its lesson in reach, and those of two courses out of reach, which all accompany it. */
function studio(): array
{
    $forge = academy();
    $course = course($forge);
    $accompanying = ['companion_id' => $course->id];

    return [$course, lesson($course, 'kept', $accompanying), [
        lesson(trashed($forge, 'Gone'), 'gone', $accompanying),
        lesson(course(Publication::query()->where('slug', 'anvil')->sole(), 'Theirs'), 'theirs', $accompanying),
    ]];
}

beforeEach(fn () => app()->register(StudioPanelProvider::class));

it('shows a nested record in an entry and a column', function () {
    [, $kept] = studio();
    $recording = Recording::query()->create(['lesson_id' => $kept->id]);

    expect(data_get(propsOf(get(STUDIO."/{$recording->id}"), 'ResourcesViewProps'), 'record.lesson__title'))->toBe('Kept')
        ->and(data_get(propsOf(get(STUDIO), 'ResourcesIndexProps'), 'records.data.*.lesson__title'))->toBe(['Kept']);
});

it('leaves out of an entry a record whose parent is out of reach', function () {
    [, , $others] = studio();
    foreach ($others as $lesson) {
        $recording = Recording::query()->create(['lesson_id' => $lesson->id]);

        expect(data_get(propsOf(get(STUDIO."/{$recording->id}"), 'ResourcesViewProps'), 'record.lesson__title'))->toBeNull();
    }
});

it('counts and lists the nested records in reach in the entries of another resource', function () {
    [$course] = studio();
    $record = data_get(propsOf(get("/studio/forge/courses/{$course->id}"), 'ResourcesViewProps'), 'record');

    expect(data_get($record, 'accompanying_count'))->toBe(1)->and(data_get($record, 'accompanying__title'))->toBe(['Kept']);
});

it('offers the nested records in reach in a select, its table and a filter', function () {
    [, $kept, $others] = studio();
    expect(getJson(STUDIO.'/fields/lesson_id/options')->assertOk()->json('*.label'))->toBe(['Kept'])
        ->and(getJson(STUDIO.'/fields/lesson_id/table')->assertOk()->json('records.data.*.title'))->toBe(['Kept'])
        ->and(getJson(STUDIO.'/filters/lesson/options')->assertOk()->json('*.label'))->toBe(['Kept']);

    postJson(STUDIO, ['lesson_id' => $kept->id])->assertRedirect();
    postJson(STUDIO, ['lesson_id' => $others[0]->id])->assertJsonValidationErrors(['lesson_id']);
    expect(Recording::query()->pluck('lesson_id')->all())->toBe([$kept->id]);
});
