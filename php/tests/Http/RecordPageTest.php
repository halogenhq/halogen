<?php

declare(strict_types=1);

use Halogen\Events\PageSaved;
use Halogen\Events\RecordUpdated;
use Halogen\Http\PageResource;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Tests\AcademyTestCase;
use Halogen\Tests\Fixtures\Academy\Course;
use Halogen\Tests\Fixtures\Academy\CourseResource;
use Halogen\Tests\Fixtures\Academy\InvitePage;
use Halogen\Tests\Fixtures\Academy\LessonResource;
use Halogen\Tests\Fixtures\Academy\OutlinePage;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Illuminate\Support\Facades\Event;

use function Pest\Laravel\get;
use function Pest\Laravel\patchJson;

uses(AcademyTestCase::class);

it('shows what the page reads of the record, among the record\'s pages', function () {
    $course = course(academy(), attributes: ['invite_code' => 'crab']);
    $page = "/academy/forge/courses/{$course->id}";

    $props = wire(propsOf(get("{$page}/invite"), 'PagesShowProps'));
    expect(data_get($props, 'record.invite_code'))->toBe('crab')
        ->and(data_get($props, 'page.slug'))->toBe("courses/{$course->id}/invite")
        ->and(data_get($props, 'page.submit'))->toBeTrue()
        ->and(data_get($props, 'breadcrumbs.*.title'))->toBe(['Courses', 'Rust', 'Invite'])
        ->and(collect((array) data_get($props, 'subNavigation'))->firstWhere('isActive', true))->toMatchArray(['label' => 'Invite', 'url' => "{$page}/invite"]);

    $props = wire(propsOf(get("{$page}/outline"), 'PagesShowProps'));
    expect(data_get($props, 'record.title'))->toBe('RUST')->and($props['page'])->not->toHaveKey('submit');
    expect(data_get($props, 'headerWidgets.*.name'))->toBe(['course-figures'])->and(data_get($props, 'widget:course-figures.stats.0.value'))->toBe(4);
    patchJson("{$page}/outline", ['title' => 'Changed'])->assertNotFound();
});

it('saves on the locked record, and tells what changed', function () {
    Event::fake([RecordUpdated::class, PageSaved::class]);
    $course = course(academy());

    teach("courses/{$course->id}/invite", ['title' => 'Rust 2', 'invite_code' => 'crab'], 'patch')->assertStatus(303)->assertRedirect("/academy/forge/courses/{$course->id}/invite");
    expect($course->refresh()->only('title', 'invite_code'))->toBe(['title' => 'Rust 2', 'invite_code' => 'crab']);
    // The model hides its code from what is told.
    Event::assertDispatched(fn (RecordUpdated $event): bool => $event->resource === CourseResource::class && array_diff(array_keys($event->changes), ['title', 'updated_at']) === [] && $event->changes['title'] === 'Rust 2');
    Event::assertNotDispatched(PageSaved::class);
});

it('opens to those whom the record\'s view and the page\'s ability allow', function () {
    $forge = academy('intern');
    $course = course($forge);
    $path = "/academy/forge/courses/{$course->id}";
    get("{$path}/invite")->assertForbidden();
    patchJson("{$path}/invite", ['title' => 'Mine'])->assertForbidden();
    expect(data_get(wire(propsOf(get($path), 'ResourcesViewProps')), 'subNavigation.*.label'))->not->toContain('Invite')->toContain('Outline');
    expect(get("{$path}/outline")->assertOk()->inertiaProps('headerWidgets'))->toBe([]);

    $secret = course($forge, 'Secret', ['secret' => true]);
    get("/academy/forge/courses/{$secret->id}/outline")->assertForbidden();
    expect($course->refresh()->title)->toBe('Rust');
});

it('has no page of a record out of reach', function (string $where) {
    $forge = academy('chief');
    $course = $where === 'trash' ? trashed($forge) : course(Publication::query()->where('slug', $where)->sole());

    get("/academy/forge/courses/{$course->id}/invite")->assertNotFound();
    patchJson("/academy/forge/courses/{$course->id}/invite", ['title' => 'Taken'])->assertNotFound();
    expect(Course::withTrashed()->findOrFail($course->id)->title)->not->toBe('Taken');
})->with(['trash', 'anvil']);

it('refuses a save from what the record no longer holds, and one that gives it to another tenant', function () {
    $course = course(academy());
    $version = data_get(wire(propsOf(get("/academy/forge/courses/{$course->id}/invite"), 'PagesShowProps')), 'record.$version');
    assert(is_string($version));
    // Another field of the record overtakes nothing here.
    $course->forceFill(['stage' => 'open'])->save();
    teach("courses/{$course->id}/invite", ['title' => 'First'], 'patch', $version);
    expect($course->refresh()->title)->toBe('First');
    teach("courses/{$course->id}/invite", ['title' => 'Second'], 'patch', $version);
    expect($course->refresh()->title)->toBe('First');

    teach("courses/{$course->id}/invite", ['title' => 'Given away', 'invite_code' => 'anvil'], 'patch');
    expect($course->refresh()->title)->toBe('First');
});

it('has no version where the record\'s resource checks none, and ignores one', function () {
    CourseResource::$checksVersions = false;
    $course = course(academy());
    $record = data_get(wire(propsOf(get("/academy/forge/courses/{$course->id}/invite"), 'PagesShowProps')), 'record');
    expect(array_key_exists('title', (array) $record))->toBeTrue()->and(array_key_exists('$version', (array) $record))->toBeFalse();
    foreach (['First' => '', 'Second' => '"another"'] as $title => $version) {
        teach("courses/{$course->id}/invite", ['title' => $title], 'patch', $version);
        expect($course->refresh()->title)->toBe($title);
    }
});

it('checks a unique value against every other record', function () {
    $forge = academy();
    $course = course($forge, attributes: ['invite_code' => 'crab']);
    course($forge, 'Go', ['invite_code' => 'gopher']);
    $check = fn (string $code) => patchJson("/academy/forge/courses/{$course->id}/invite", ['invite_code' => $code], ['Precognition' => 'true', 'Precognition-Validate-Only' => 'invite_code']);

    $check('crab')->assertNoContent();
    $check('gopher')->assertJsonValidationErrorFor('invite_code');
});

it('has its pages in the test kit', function () {
    /** @var AcademyTestCase $this */
    $forge = academy();
    $course = course($forge);
    $courses = $this->panel('academy', $forge)->resource(CourseResource::class);

    expect($courses->page(OutlinePage::class, $course)->component)->toBe('Halogen/Pages/Show');
    $courses->savePage(InvitePage::class, $course, ['title' => 'Kit'])->assertRedirect();
    expect($course->refresh()->title)->toBe('Kit');
});

it('registers one of each resource that lists the page', function () {
    $resources = PanelResources::build(app(Panels::class)->get('academy'), app());

    expect($resources)->toHaveKey(PageResource::nameOf(CourseResource::class, InvitePage::class));
});

it('heads the page with what it says of the record, and leads to it from anywhere', function () {
    $forge = academy();
    $course = course($forge);
    $props = wire(propsOf(get("/academy/forge/courses/{$course->id}/outline"), 'PagesShowProps'));
    expect(data_get($props, 'page.title'))->toBe('Outline of Rust, as RUST')
        ->and(data_get($props, 'breadcrumbs.*.title'))->toBe(['Courses', 'Rust', 'Outline'])
        ->and(OutlinePage::url($course))->toBe("http://localhost/academy/forge/courses/{$course->id}/outline")
        ->and(OutlinePage::url($course, CourseResource::class))->toBe(OutlinePage::url($course))
        ->and(fn () => OutlinePage::url($course, LessonResource::class))->toThrow(LogicException::class, 'lists');
});
