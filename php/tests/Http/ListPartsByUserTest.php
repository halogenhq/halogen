<?php

declare(strict_types=1);

use Halogen\Action\DeleteBulkAction;
use Halogen\Eloquent\Columns;
use Halogen\Table\FiltersGrid;
use Halogen\Table\FiltersSection;
use Halogen\Table\SelectFilter;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Halogen\Tests\AcademyTestCase;
use Halogen\Tests\Fixtures\Academy\Course;
use Halogen\Tests\Fixtures\Academy\CourseResource;

use function Pest\Laravel\from;
use function Pest\Laravel\get;

uses(AcademyTestCase::class);

const AUDITED_LENS = '/academy/forge/courses/lenses/by-length';

beforeEach(function () {
    tableOfCourses(fn (Columns $course): Table => Table::make([TextColumn::make($course->title)])
        ->filters([SelectFilter::make($course->stage)->options(['open' => 'Open', 'closed' => 'Closed'])->default('open')->visibleFor('audit'), TernaryFilter::nullable($course->cover)])
        ->filtersFormSchema([FiltersSection::make('Enrolment', ['stage']), FiltersGrid::make(['cover'])])
        ->tabs([Tab::make('closed')->filter($course->stage, 'closed')->visibleFor('audit'), Tab::make('all')])
        ->defaultTab('closed'));
});

it('shows a filter and a tab to those whom the policy allows, and their address tells nobody else anything', function () {
    $forge = academy('chief');
    course($forge, 'Rust', ['stage' => 'open']);
    course($forge, 'Zig', ['stage' => 'closed']);

    $parts = fn (array $props): array => [data_get($props, 'resource.table.filters.*.name'), data_get($props, 'resource.table.tabs.*.name'), data_get($props, 'resource.table.filtersFormSchema.*.filters'), data_get($props, 'resource.table.defaultTab')];
    expect($parts(courses()))->toBe([['stage', 'cover'], ['closed', 'all'], [['stage'], ['cover']], 'closed'])
        ->and(coursesOf('?tab=all'))->toBe(['Rust'])
        ->and(coursesOf('?tab=closed&filter[stage]='))->toBe(['Zig']);

    auth()->user()?->forceFill(['role' => 'editor'])->save();
    expect($parts(courses()))->toBe([['cover'], ['all'], [['cover']], null])
        ->and(coursesOf('?tab=closed&filter[stage]=closed'))->toBe(coursesOf())->toHaveCount(2)
        ->and(data_get(courses('?tab=closed&filter[stage]=closed'), 'query.filters'))->toBe([]);
    get('/academy/forge/courses/filters/stage/options')->assertNotFound();
});

it('runs nothing on every match of a filter or a tab that the user does not see', function (string $query) {
    $forge = academy();
    course($forge, 'Rust', ['stage' => 'open']);
    course($forge, 'Zig', ['stage' => 'closed']);
    tableOfCourses(fn (Columns $course): Table => Table::make([TextColumn::make($course->title)])
        ->filters([SelectFilter::make($course->stage)->options(['open' => 'Open'])->visibleFor('audit')])
        ->tabs([Tab::make('all'), Tab::make('open')->filter($course->stage, 'open')->visibleFor('audit')])
        ->toolbarActions([DeleteBulkAction::make()]));

    from('/academy/forge/courses')->post("/academy/forge/courses/bulk-actions/delete?{$query}", ['all' => true, 'input' => []])->assertRedirect('/academy/forge/courses');
    expect(Course::query()->count())->toBe(2);
})->with(['filter[stage]=open', 'tab=open']);

it('opens a lens to those whom the policy allows beside its viewAny', function () {
    CourseResource::$lensAbility = 'audit';
    course(academy('chief'));
    get(AUDITED_LENS)->assertOk();
    expect(data_get(courses(), 'subNavigation.*.url'))->toContain(AUDITED_LENS);

    auth()->user()?->forceFill(['role' => 'editor'])->save();
    get(AUDITED_LENS)->assertForbidden();
    get(AUDITED_LENS.'/filters/stage/options')->assertForbidden();
    $urls = data_get(courses(), 'subNavigation.*.url');
    expect($urls)->toHaveCount(2)->and($urls)->not->toContain(AUDITED_LENS);
});
