<?php

declare(strict_types=1);

use Halogen\Action\ActionGroup;
use Halogen\Action\CreateAction;
use Halogen\Action\Definition;
use Halogen\Action\UrlAction;
use Halogen\Schema\Status;
use Halogen\Tests\AcademyTestCase;
use Halogen\Tests\Fixtures\Academy\Announce;
use Halogen\Tests\Fixtures\Academy\Course;
use Halogen\Tests\Fixtures\Academy\CourseLessons;
use Halogen\Tests\Fixtures\Academy\CourseResource;
use Halogen\Tests\Fixtures\Academy\ExerciseResource;
use Halogen\Tests\Fixtures\Academy\LessonResource;
use Halogen\Tests\Fixtures\Academy\Pin;
use Halogen\Tests\Fixtures\Academy\Reopen;
use Halogen\Tests\Fixtures\Newsroom\Publication;

use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\post;

uses(AcademyTestCase::class);

beforeEach(function () {
    Pin::$pinned = [];
    CourseLessons::$headerActions = fn (): array => [
        Pin::class,
        CreateAction::make(),
        UrlAction::make('Read')->urlUsing(fn (Course $course): ?string => $course->secret ? null : "https://example.com/courses/{$course->id}"),
    ];
});

/** @return array<array-key, mixed> The lessons' table on a page of the course. */
function lessonsOn(Course $course, string $page): array
{
    $props = wire(propsOf(get("/academy/forge/courses/{$course->id}{$page}?relation=lessons"), $page === '' ? 'ResourcesViewProps' : 'ResourcesEditProps'));

    return (array) $props['relationManager:lessons'];
}

it('shows the owner\'s actions over the related records, in their order', function () {
    $course = course(academy());
    $table = lessonsOn($course, '/edit');

    expect(data_get($table, 'resource.table.headerActions.*.name'))->toBe(['pin', 'create', 'read'])
        ->and($table['headerActionStates'])->toBe(['pin' => [], 'read' => ['url' => "https://example.com/courses/{$course->id}"]]);

    from("/academy/forge/courses/{$course->id}/edit")->post("/academy/forge/courses/{$course->id}/actions/pin")->assertRedirect("/academy/forge/courses/{$course->id}/edit");
    expect(Pin::$pinned)->toBe(['Course Rust']);
});

it('shows the owner\'s actions on a manager that is read-only', function () {
    $course = course(academy());

    expect(data_get(lessonsOn($course, ''), 'resource.table.headerActions.*.name'))->toBe(['pin', 'read']);
});

it('asks the owner\'s policy for each, and hides a link without a URL', function () {
    $forge = academy('chief');
    $secret = course($forge, 'Secret', ['secret' => true]);
    expect(data_get(lessonsOn($secret, '/edit'), 'resource.table.headerActions.*.name'))->toBe(['pin', 'create']);

    become('proofreader');
    $open = course($forge);
    expect(data_get(lessonsOn($open, ''), 'resource.table.headerActions.*.name'))->toBe(['read']);
    post("/academy/forge/courses/{$open->id}/actions/pin")->assertForbidden();
    $elsewhere = course(Publication::query()->where('slug', 'anvil')->sole());
    post("/academy/forge/courses/{$elsewhere->id}/actions/pin")->assertNotFound();
    expect(Pin::$pinned)->toBe([]);
});

it('has no states where the header shows nothing of the owner', function () {
    CourseLessons::$headerActions = null;

    expect(lessonsOn(course(academy()), '/edit'))->not->toHaveKey('headerActionStates');
});

it('runs an owner\'s action through the test kit', function () {
    /** @var AcademyTestCase $this */
    $forge = academy();

    $this->panel('academy', $forge)->resource(CourseResource::class)->callAction(Pin::class, course($forge))->assertNotified(Status::Success, 'Pinned.');
});

it('refuses what has no place over a manager\'s table', function () {
    // @phpstan-ignore assign.propertyType
    CourseLessons::$headerActions = fn (): array => [ActionGroup::make([Pin::class]), Announce::class, Pin::class, CreateAction::make(), Pin::using(fn (Definition $action): Definition => $action->name('create')), Reopen::using(fn (Definition $action): Definition => $action->name('close'))];

    expect(faults([new CourseResource, new LessonResource, new ExerciseResource]))
        ->toContain(CourseLessons::class.'::headerActions() has a group')
        ->toContain(CourseLessons::class.'::headerActions(): [announce] can\'t run there: it runs on no record')
        ->toContain(CourseLessons::class.'::headerActions(): two actions are [create]')
        ->toContain(CourseResource::class.': two actions of its records are [close]');
});
