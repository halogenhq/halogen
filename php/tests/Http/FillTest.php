<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Form\CheckboxList;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Field;
use Halogen\Form\TagsInput;
use Halogen\Form\TextInput;
use Halogen\Form\TimePicker;
use Halogen\Form\Toggle;
use Halogen\Tests\AcademyTestCase;
use Halogen\Tests\Fixtures\Models\Booking;
use Halogen\Tests\Fixtures\Newsroom\Publication;

use function Pest\Laravel\get;

uses(AcademyTestCase::class);

/**
 * @param  array<string, mixed>  $fill
 * @return array<string, mixed>
 */
function startedWith(string $path, array $fill): array
{
    return wire(propsOf(get("/academy/forge/{$path}/create?".http_build_query(['fill' => $fill])), 'ResourcesCreateProps'));
}

it('starts the create page with what its URL holds of the fields that the user may write', function () {
    $forge = academy('chief');
    $course = course($forge);
    $theirs = course(Publication::query()->where('slug', 'anvil')->sole(), 'Anvil');

    $props = startedWith("courses/{$course->id}/lessons", ['title' => 'Intro', 'companion_id' => (string) $course->id, 'handout' => 'handouts/other.png', 'course_id' => (string) $theirs->id, 'none' => 'x']);
    $defaults = collect((array) data_get($props, 'resource.form.components'))->pluck('default', 'name')->all();
    expect($defaults)->toBe(['title' => 'Intro', 'slug' => null, 'companion_id' => $course->id, 'handout' => null])
        ->and($props['optionLabels'])->toBe(['companion_id' => 'Rust']);

    expect(startedWith("courses/{$course->id}/lessons", ['companion_id' => (string) $theirs->id])['optionLabels'])->toBe([])
        ->and(data_get(startedWith('courses', ['stage' => 'open']), 'resource.form.components.1.default'))->toBeNull()
        ->and(data_get(startedWith("courses/{$course->id}/exercises", ['remind' => '0']), 'resource.form.components.1.default'))->toBeTrue();
});

it('leaves the page as it is for a value of another kind', function (string $query) {
    $course = course(academy('chief'));

    $props = wire(propsOf(get("/academy/forge/courses/{$course->id}/lessons/create?{$query}"), 'ResourcesCreateProps'));

    expect(collect((array) data_get($props, 'resource.form.components'))->pluck('default')->filter()->all())->toBe([]);
})->with(['fill=x', 'fill[title][]=x', 'fill[title][a]=x', 'fill[title]=%FF', 'fill[companion_id]=rust', 'fill[companion_id][]=1']);

it('reads a text of the URL as the field\'s own value', function () {
    $booking = new Columns(Booking::class);
    /** @var list<array{Field, mixed, mixed}> $cases */
    $cases = [
        [TextInput::make($booking->capacity), '40', 40],
        [TextInput::make($booking->capacity), 'many', null],
        [Toggle::make($booking->paid), '1', true],
        [Toggle::make($booking->paid)->default(true), 'false', false],
        [Toggle::make($booking->paid)->default(true), 'perhaps', true],
        [DateTimePicker::make($booking->announced_on), '2026-12-23', '2026-12-23'],
        [DateTimePicker::make($booking->announced_on), 'tomorrow', null],
        [TimePicker::make($booking->title), '09:30', '09:30:00'],
        [TimePicker::make($booking->title), '25:00', null],
        [TagsInput::make($booking->tags), ['a', 'b'], ['a', 'b']],
        [TagsInput::make($booking->tags), 'a', ['a']],
        [CheckboxList::make($booking->tags)->options(['a' => 'A']), [['a']], []],
    ];

    foreach ($cases as [$field, $asked, $value]) {
        expect($field->startingWith($asked)->defaults()[$field->name()] ?? null)->toBe($value);
    }
});
