<?php

declare(strict_types=1);

use Halogen\Panel;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\ResourceAdditions;
use Halogen\Table\SelectFilter;
use Halogen\Table\TextColumn;
use Halogen\Tests\AcademyTestCase;
use Halogen\Tests\Fixtures\Academy\Close;
use Halogen\Tests\Fixtures\Academy\CourseResource;
use Halogen\Tests\Fixtures\Academy\ExtendedPanelProvider;
use Halogen\Tests\Fixtures\Academy\Open;
use Halogen\Tests\Fixtures\Academy\Pin;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Newsroom\Publication;

use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\post;

uses(AcademyTestCase::class);

const EXTENDED = '/extended/forge/courses';

beforeEach(function () {
    app()->register(ExtendedPanelProvider::class);
    Pin::$pinned = [];
});

it('adds to each list, its lenses and its records what the panel gives it', function () {
    $course = course(academy(), 'Rust', ['stage' => 'open']);

    foreach ([EXTENDED, EXTENDED.'/lenses/open-courses'] as $list) {
        $props = wire(propsOf(get($list), 'ResourcesIndexProps'));
        expect(collect((array) data_get($props, 'resource.table.columns.*.name'))->last())->toBe('letters')
            ->and(collect((array) data_get($props, 'resource.table.filters.*.name'))->last())->toBe('length')
            ->and(collect((array) data_get($props, 'resource.table.recordActions.*.name'))->last())->toBe('pin')
            ->and(collect((array) data_get($props, 'resource.table.toolbarActions.*.name'))->last())->toBe('pin-selected')
            ->and(data_get($props, 'headerActions.*.name'))->toContain('announce');
    }
    expect(data_get(propsOf(get(EXTENDED."/{$course->id}/edit"), 'ResourcesEditProps'), 'headerActions.*.name'))->toBe(['delete', 'proofread'])
        ->and(data_get(get('/academy/forge/courses')->inertiaProps('resource'), 'table.columns.*.name'))->not->toContain('letters')
        ->and(data_get(get(EXTENDED."/{$course->id}/lessons")->inertiaProps('resource'), 'table.recordActions.*.name'))->not->toContain('pin');
});

it('narrows the list by a filter that the panel adds, within the tenant', function () {
    $forge = academy();
    course($forge, 'Rust');
    course($forge, 'Borrowing');
    course(Publication::query()->where('slug', 'anvil')->sole(), 'Go');

    expect(data_get(get(EXTENDED.'?filter[length]=short')->inertiaProps('records'), 'data.*.title'))->toBe(['Rust']);
});

it("runs an added action under each resource's policy, on the records of the tenant", function () {
    $forge = academy();
    [$course, $kept] = [course($forge), course($forge, 'Pinned')];
    $anvil = course(Publication::query()->where('slug', 'anvil')->sole(), 'Go');

    from(EXTENDED)->post(EXTENDED."/{$course->id}/actions/pin", ['input' => []])->assertRedirect(EXTENDED);
    post(EXTENDED."/{$course->id}/actions/proofread", ['input' => []])->assertRedirect();
    post(EXTENDED."/{$anvil->id}/actions/pin", ['input' => []])->assertNotFound();
    from(EXTENDED)->post(EXTENDED.'/bulk-actions/pin-selected', ['keys' => [(string) $course->id, (string) $kept->id, (string) $anvil->id], 'input' => []]);
    expect(Pin::$pinned)->toBe(['Course Rust', 'Course Rust', 'Course Rust']);
    post(EXTENDED.'/actions/announce', ['input' => []])->assertRedirect();

    become('proofreader');
    post(EXTENDED."/{$course->id}/actions/pin", ['input' => []])->assertForbidden();
    post(EXTENDED.'/actions/announce', ['input' => []])->assertForbidden();
    from(EXTENDED)->post(EXTENDED.'/bulk-actions/pin-selected', ['keys' => [(string) $course->id], 'input' => []]);
    expect(Pin::$pinned)->toHaveCount(3);
});

it('refuses at boot what the resource has already', function () {
    $panel = Panel::make('clashing')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)->filesDisk('local')
        ->resources([CourseResource::class])
        ->resourcesUsing(fn (Resource $resource, ResourceAdditions $additions) => $additions
            ->addRecordActions([Open::class])
            ->addRecordHeaderActions([Close::class, Close::class])
            ->addColumns([TextColumn::loaded('title', fn (): array => [])])
            ->addFilters([SelectFilter::query('stage')->options(['open' => 'Open'])->queryUsing(fn () => null)]));

    expect(faults(array_values(PanelResources::build($panel->definition(), app()))))
        ->toContain('::table() recordActions: two actions are [open].', '::editHeaderActions(): two actions are [close].', ': two columns are [title].', 'two filters are [stage].');
});
