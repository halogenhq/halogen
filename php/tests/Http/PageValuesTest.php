<?php

declare(strict_types=1);

use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\CustomPage;
use Halogen\InvalidDeclarations;
use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\PanelChecks;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Tests\CatalogTestCase;
use Halogen\Tests\Fixtures\Academy\Course;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Catalog\CatalogPage;
use Halogen\Tests\Fixtures\Catalog\Certify;
use Halogen\Tests\Fixtures\Catalog\EntryPage;
use Halogen\Tests\Fixtures\Catalog\ProposalPage;
use Halogen\Tests\Fixtures\Faults\FaultyEntryPage;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Inertia\Testing\AssertableInertia;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\postJson;

uses(CatalogTestCase::class);

it('reads the value of its URL in the title, the props and the handlers', function () {
    $course = course(academy());
    $page = "/catalog/forge/catalog/{$course->id}";

    $props = wire(propsOf(get("{$page}?tab=dates"), 'HostPageProps'));
    expect($props['title'])->toBe("Course {$course->id}")
        ->and($props['props'])->toBe(['course' => (string) $course->id, 'enrolUrl' => url("{$page}/enrol"), 'tab' => 'dates'])
        ->and($props['breadcrumbs'] ?? null)->toBe([['title' => 'Catalog', 'url' => '/catalog/forge/catalog'], ['title' => "Course {$course->id}"]]);
    postJson("{$page}/enrol")->assertOk()->assertExactJson(['enrolled' => (string) $course->id]);
    expect(EntryPage::url(['course' => $course->id, 'tab' => 'dates']))->toBe(url("{$page}?tab=dates"));

    expect(wire(propsOf(get('/catalog/forge/terms/2027/spring'), 'HostPageProps'))['props'])->toBe(['at' => ['2027', 'spring']]);
});

it('asks the ability of the record before the props, each handler, each action and each download', function () {
    $forge = academy('intern');
    [$open, $secret] = [course($forge), course($forge, 'Secret', ['secret' => true])];
    get("/catalog/forge/catalog/{$open->id}")->assertOk();
    $page = "/catalog/forge/catalog/{$secret->id}";
    get($page)->assertForbidden();
    postJson("{$page}/enrol")->assertForbidden();
    postJson("{$page}/actions/certify")->assertForbidden();
    postJson("{$page}/actions/certify/form-state")->assertForbidden();

    $at = fn (Course $course): string => (string) from("/catalog/forge/catalog/{$course->id}")->post("/catalog/forge/catalog/{$course->id}/actions/certificate", [], ['X-Inertia' => 'true'])->assertStatus(409)->headers->get('X-Inertia-Location');
    $link = $at($open);
    expect($link)->toStartWith("/catalog/forge/catalog/{$open->id}/actions/downloads/");
    $open->update(['secret' => true]);
    get($link)->assertForbidden();
    $open->update(['secret' => false]);
    from("/catalog/forge/catalog/{$open->id}")->get($link)->assertRedirect("/catalog/forge/catalog/{$open->id}")->assertInertiaFlash('toasts.0.title', "Certified {$open->id}");
});

it('has no page of a value that names no record of the tenant, or that isn\'t one', function () {
    $forge = academy('chief');
    $foreign = course(Publication::query()->where('slug', 'anvil')->sole());
    $gone = trashed($forge);
    foreach ([(string) $foreign->id, (string) $gone->id, '999999'] as $value) {
        get("/catalog/forge/catalog/{$value}")->assertNotFound();
        postJson("/catalog/forge/catalog/{$value}/enrol")->assertNotFound();
        postJson("/catalog/forge/catalog/{$value}/actions/certify")->assertNotFound();
    }
    foreach (['catalog/none', "catalog/{$foreign->id}abc", 'catalog/1%2F2', 'terms/27/spring'] as $path) {
        get("/catalog/forge/{$path}")->assertNotFound();
    }
});

it('asks an action of the page\'s model about its record', function () {
    $course = course(academy('proofreader'));
    $page = "/catalog/forge/catalog/{$course->id}";

    $props = wire(propsOf(get($page), 'HostPageProps'));
    expect(data_get($props, 'headerActions.*.name'))->toBe([]);
    postJson("{$page}/actions/certify")->assertForbidden();

    $editor = Editor::query()->sole();
    $editor->update(['role' => 'editor']);
    actingAs($editor);
    /** @var CatalogTestCase $this */
    $catalog = $this->panel('catalog', Publication::query()->where('slug', 'forge')->sole());
    $catalog->callPageAction(EntryPage::class, Certify::class, values: ['course' => $course->id])->assertSaved();
    expect(data_get(wire(propsOf(get($page), 'HostPageProps')), 'headerActions.*.name'))->toBe(['certify', 'certificate', 'syllabus'])
        ->and(fn () => $catalog->callPageAction(EntryPage::class, Certify::class))->toThrow(LogicException::class, 'holds [course]');
});

it('goes before a page with a value in the place of its segment', function () {
    academy();

    get('/catalog/forge/catalog/new')->assertOk()->assertInertia(fn (AssertableInertia $page): AssertableInertia => $page->component('Proposal')->etc());
    expect(ProposalPage::url())->toBe(url('/catalog/forge/catalog/new'));
});

it('has no item, and keeps the one of the page above it', function () {
    $course = course(academy());
    $props = wire(propsOf(get("/catalog/forge/catalog/{$course->id}"), 'HostPageProps'));
    expect(data_get($props, 'panel.navigation.*.items.*.label'))->toBe(['Courses', 'Proposal', 'Catalog', 'Archive'])
        ->and(data_get($props, 'panel.navigation.*.items.*.activePattern'))->toContain('/catalog/forge/catalog*');

    $props = wire(propsOf(get('/catalog/forge/archive/years/2026'), 'HostPageProps'));
    expect(data_get($props, 'breadcrumbs.*.title'))->toBe(['Archive', 'Archive', 'Year'])
        ->and(data_get($props, 'subNavigation'))->toBe([['label' => 'Archive', 'url' => '/catalog/forge/archive/years', 'isActive' => true]]);
});

it('keeps its actions from programs, and their runs from the activity page', function () {
    $course = course(academy('chief'));
    postJson("/catalog/forge/catalog/{$course->id}/actions/certify")->assertRedirect();

    $resources = PanelResources::build(app(Panels::class)->get('catalog'), app());
    expect(in_array(CatalogPage::class, $offered = array_keys(PanelResources::pagesOf($resources)), true))->toBeTrue()
        ->and(in_array(EntryPage::class, $offered, true))->toBeFalse()
        ->and(ActivityLogEntry::query()->where('resource', 'catalog/{course}')->count())->toBe(1)
        ->and(data_get(get('/catalog/forge/activity')->assertOk()->inertiaProps(), 'records.data'))->toBe([]);
});

it('leads the tenant menu to the page above the value, or home', function (string $path, string $url) {
    $course = course(academy());
    $path = str_replace('{course}', (string) $course->id, $path);
    $component = get($path)->assertOk()->inertiaPage()['component'];

    get($path, ['X-Inertia' => 'true', 'X-Inertia-Version' => version('catalog'), 'X-Inertia-Partial-Component' => $component, 'X-Inertia-Partial-Data' => 'tenants'])->assertJsonPath('props.tenants.0.url', $url);
})->with([
    ['/catalog/forge/catalog/{course}', '/catalog/anvil/catalog'],
    ['/catalog/forge/terms/2027/spring', '/catalog/anvil'],
]);

it('refuses a slug that no URL of a page can have', function (string $slug, string $problem) {
    app()->bind(EntryPage::class, fn (): FaultyEntryPage => new FaultyEntryPage($slug));

    expect(fn () => PanelResources::build(app(Panels::class)->get('catalog'), app()))->toThrow(LogicException::class, $problem);
})->with([
    'a first value' => ['{id}', 'starts with a value'],
    'one of two names' => ['entries/{id}/{id}', 'two values of one name'],
    'the tenant' => ['entries/{tenant}', "as the panel's own routes do"],
    'a field' => ['entries/{course:slug}', "reads a model's field"],
    'an optional one' => ['entries/{id?}', 'no value in snake case'],
    'another case' => ['entries/{courseId}', 'no value in snake case'],
    'part of a segment' => ['entries/course-{id}', 'no value in snake case'],
    'no kebab case' => ['Entries/{id}', "isn't in kebab case"],
    'a resource\'s record' => ['courses/{id}', 'Extend RecordPage'],
    'the panel\'s own' => ['uploads/{id}', 'the panel has what is under [uploads]'],
    'another page\'s' => ['terms/{at}/{of}', 'are at the same URLs'],
]);

/** @return list<string> */
function pageFaults(CustomPage $page, ?NavigationItem $item = null): array
{
    app()->instance($page::class, $page);
    $panel = Panel::make('annex')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)->pages([$page::class])->navigationItems($item === null ? [] : [$item])->definition();
    try {
        app(PanelChecks::class)->run($panel, PanelResources::build($panel, app()));
    } catch (InvalidDeclarations $invalid) {
        return explode("\n- ", $invalid->getMessage());
    }

    return [];
}

it('takes a fixed segment in the place of another page\'s value', function () {
    app()->bind(EntryPage::class, fn (): FaultyEntryPage => new FaultyEntryPage('terms/2027/{term}'));

    expect(PanelResources::build(app(Panels::class)->get('catalog'), app()))->toHaveKey(EntryPage::class);
});

it('refuses what a page with a value can\'t have', function () {
    $faults = implode("\n", pageFaults(new FaultyEntryPage));

    expect($faults)->toContain(
        'FaultyEntryPage::navigationIcon() is of an item',
        'FaultyEntryPage::navigationGroup() is of an item',
        'FaultyEntryPage::navigationLabel() is of an item',
        'FaultyEntryPage::navigationBadge() is of an item',
        'FaultyEntryPage::where() names [other]',
        '[certify-later] runs on the queue',
        '[attach] uploads a file',
    );
    expect(implode("\n", pageFaults(new FaultyEntryPage, NavigationItem::for(FaultyEntryPage::class))))->toContain('has a value in its slug, which an item has none of')
        ->and(implode("\n", pageFaults(new FaultyEntryPage('entries'))))->toContain('abilityRecord() is for a page whose slug holds a value');
});
