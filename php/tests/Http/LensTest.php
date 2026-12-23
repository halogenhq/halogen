<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Lens;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\AcademyTestCase;
use Halogen\Tests\Fixtures\Academy\Course;
use Halogen\Tests\Fixtures\Academy\CourseResource;
use Halogen\Tests\Fixtures\Newsroom\Publication;

use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\post;

uses(AcademyTestCase::class);

const LENS = '/academy/forge/courses/lenses/open-courses';

it('lists what its query keeps of the records that the user reaches, with its own table', function () {
    $forge = academy();
    course($forge, 'Zig', ['stage' => 'open']);
    $busy = course($forge, 'Rust', ['stage' => 'open']);
    lesson($busy);
    course($forge, 'Closed', ['stage' => 'closed']);
    $anvil = course(Publication::query()->where('slug', 'anvil')->sole(), 'Go');

    $props = wire(propsOf(get(LENS), 'ResourcesIndexProps'));
    expect(data_get($props, 'records.data.*.title'))->toBe(['Rust', 'Zig'])
        ->and(data_get($props, 'resource.table.columns.*.name'))->toBe(['title', 'lessons_count'])
        ->and(data_get($props, 'resource.slug'))->toBe('courses')
        ->and(data_get($props, 'resource.lens'))->toBe('open-courses')
        ->and(data_get($props, 'resource.breadcrumbs'))->toBe([['title' => 'Courses', 'url' => '/academy/forge/courses']])
        ->and($props['heading'])->toBe(['breadcrumb' => 'Open courses', 'title' => 'Open courses'])
        ->and(data_get($props, 'subNavigation.*.url'))->toBe(['/academy/forge/courses', LENS, '/academy/forge/courses/lenses/by-length'])
        ->and(data_get($props, 'subNavigation.1.isActive'))->toBeTrue();
    expect($anvil->exists)->toBeTrue();
});

it('opens to those who may list the records', function () {
    academy('stringer');

    get(LENS)->assertForbidden();
    get(LENS.'/filters/stage/options')->assertForbidden();
    get('/academy/forge/courses/lenses/closed-courses')->assertNotFound();
});

it('runs a bulk action on the records that it lists alone', function () {
    $forge = academy('chief');
    $open = course($forge, 'Rust', ['stage' => 'open']);
    $closed = course($forge, 'Closed', ['stage' => 'closed']);
    $anvil = course(Publication::query()->where('slug', 'anvil')->sole(), 'Go');

    from(LENS)->post(LENS.'/bulk-actions/delete', ['keys' => [(string) $closed->id, (string) $anvil->id], 'input' => []]);
    expect(Course::query()->count())->toBe(3);
    from(LENS)->post(LENS.'/bulk-actions/delete', ['all' => true, 'input' => []])->assertRedirect(LENS);
    expect(Course::query()->pluck('id')->all())->toBe([$closed->id, $anvil->id])->and($open->refresh()->trashed())->toBeTrue();
});

it('runs its rows\' actions under the record, and leads a delete back to the lens', function () {
    $course = course(academy('chief'), attributes: ['stage' => 'open']);

    from(LENS)->post("/academy/forge/courses/{$course->id}/actions/rename")->assertRedirect(LENS);
    expect($course->refresh()->title)->toBe('Renamed');
    from(LENS)->post("/academy/forge/courses/{$course->id}/actions/delete")->assertRedirect(LENS);
    post("/academy/forge/courses/{$course->id}/actions/finish")->assertNotFound();
});

it('is in the test kit', function () {
    /** @var AcademyTestCase $this */
    $forge = academy('chief');
    $course = course($forge, attributes: ['stage' => 'open']);
    $lens = $this->panel('academy', $forge)->resource(CourseResource::class)->lens('open-courses');

    $lens->index()->assertCanSeeTableRecords($course);
    $lens->callBulkAction('delete', [$course]);
    expect($course->refresh()->trashed())->toBeTrue();
});

it('refuses a lens whose routes or name another has', function () {
    $courses = new class extends Resource
    {
        protected string $model = Course::class;

        public function form(Columns $course): Form
        {
            return Form::make([]);
        }

        public function table(Columns $course): Table
        {
            return Table::make([])->tabs([Tab::make('drafts')]);
        }
    };
    $course = new Columns(Course::class);
    $lens = fn (string $name): Lens => Lens::make($name)->table(fn (): Table => Table::make([TextColumn::make($course->title)]));

    expect(faults([$courses, $courses->through($lens('edit'))]))->toContain('has the slug [edit], which the panel has')
        ->and(faults([$courses, $courses->through($lens('drafts'))]))->toContain('has the name of a tab of the list.')
        ->and(faults([$courses, $courses->through(Lens::make('empty'))]))->toContain('has no columns');
});
