<?php

declare(strict_types=1);

use Halogen\Ai\Tools\PanelPages;
use Halogen\Api\ApiAccess;
use Halogen\Events\PageSaved;
use Halogen\Events\RecordUpdated;
use Halogen\Http\PageResource;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Records\Exposed;
use Halogen\Schema\Status;
use Halogen\Tests\AcademyTestCase;
use Halogen\Tests\Fixtures\Academy\Close;
use Halogen\Tests\Fixtures\Academy\Course;
use Halogen\Tests\Fixtures\Academy\CourseResource;
use Halogen\Tests\Fixtures\Academy\InvitePage;
use Halogen\Tests\Fixtures\Academy\LessonResource;
use Halogen\Tests\Fixtures\Academy\OutlinePage;
use Halogen\Tests\Fixtures\Academy\Pin;
use Halogen\Tests\Fixtures\Academy\Rename;
use Halogen\Tests\Fixtures\Faults\FaultyOutlinePage;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Transfers\PanelSession;
use Illuminate\Support\Facades\Event;

use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\post;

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

it('runs the actions of its header on the record, at the record\'s own address', function () {
    $course = course(academy(), 'Rust');
    Pin::$pinned = [];
    $props = wire(propsOf(get("/academy/forge/courses/{$course->id}/outline"), 'PagesShowProps'));

    expect($props['actionRecord'])->toBe(['resource' => 'courses', 'key' => (string) $course->id, 'title' => 'Rust', 'modelLabel' => 'course'])
        ->and(data_get($props, 'page.headerActions.*.name'))->toBe(['edit', null, 'announce', 'read'])
        ->and(data_get($props, 'page.headerActions.1.group.*.name'))->toBe(['pin', 'close'])
        ->and(data_get($props, 'actionStates.edit.url'))->toBe("/academy/forge/courses/{$course->id}/edit")
        ->and(data_get($props, 'actionStates.read.url'))->toBe("https://example.com/courses/{$course->id}");

    // No other place has it.
    from("/academy/forge/courses/{$course->id}/outline")->post("/academy/forge/courses/{$course->id}/actions/pin")->assertRedirect("/academy/forge/courses/{$course->id}/outline");
    expect(Pin::$pinned)->toBe(['Course Rust']);
    post('/academy/forge/courses/actions/announce')->assertRedirect();

    expect(wire(propsOf(get("/academy/forge/courses/{$course->id}/invite"), 'PagesShowProps')))->not->toHaveKey('actionRecord');
});

it('asks each action of its header for its own policy', function () {
    $forge = academy('proofreader');
    $course = course($forge);
    Pin::$pinned = [];

    expect(data_get(wire(propsOf(get("/academy/forge/courses/{$course->id}/outline"), 'PagesShowProps')), 'page.headerActions.*.name'))->toBe(['read']);
    post("/academy/forge/courses/{$course->id}/actions/pin")->assertForbidden();

    become('chief');
    $other = course(Publication::query()->where('slug', 'anvil')->sole());
    post("/academy/forge/courses/{$other->id}/actions/pin")->assertNotFound();
    expect(Pin::$pinned)->toBe([]);
});

it('runs the actions of its header through the test kit', function () {
    /** @var AcademyTestCase $this */
    $forge = academy();
    $course = course($forge, 'Kit');
    Pin::$pinned = [];

    $this->panel('academy', $forge)->resource(CourseResource::class)->callAction(Pin::class, $course)->assertNotified(Status::Success, 'Pinned.');
    expect(Pin::$pinned)->toBe(['Course Kit']);
});

it('sends the client of an assistant to the page that has the action', function () {
    $forge = academy();
    $course = course($forge);
    $url = app(PanelSession::class)->under(app(Panels::class)->get('academy'), $forge, function () use ($course): ?string {
        $courses = app(PanelResources::class)->get(CourseResource::class);

        return app(PanelPages::class)->ofRecord(new Exposed($courses, ApiAccess::none()), 'pin', $course, null);
    });

    expect($url)->toBe("http://localhost/academy/forge/courses/{$course->id}/outline?action=pin&record={$course->id}");
});

it('refuses a header that its record can\'t run', function () {
    app()->bind(OutlinePage::class, FaultyOutlinePage::class);
    $resources = PanelResources::build(app(Panels::class)->get('academy'), app());

    expect(faults(array_values($resources)))
        ->toContain(FaultyOutlinePage::class.'::headerActions(): [open-selected] can\'t run there: it runs on the selected records')
        ->toContain(FaultyOutlinePage::class.'::headerActions(): [finish] has a handle() whose $record doesn\'t take the Course')
        ->toContain(FaultyOutlinePage::class.'::headerActions(): [export] opens the dialog of a list')
        ->toContain(FaultyOutlinePage::class.'::headerActions(): two actions are [finish]')
        ->toContain(CourseResource::class.': two actions of its records are [close], '.Close::class.' and '.Rename::class.'. Give one a name() of its own.');
});
