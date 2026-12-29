<?php

declare(strict_types=1);

use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\StudioTestCase;
use Illuminate\Support\Facades\Exceptions;
use Illuminate\Support\Facades\Session;
use Illuminate\Testing\TestResponse;
use Inertia\Testing\AssertableInertia;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\post;

uses(StudioTestCase::class);

/**
 * @param  TestResponse<Response>  $page
 * @return array<string, list<string>> The labels of each group's items, a child's under its parent's.
 */
function sidebarOf(TestResponse $page): array
{
    $groups = [];
    foreach ((array) $page->inertiaProps('panel.navigation') as $group) {
        /** @var list<array{label: string, children?: list<array{label: string}>}> $items */
        $items = data_get($group, 'items');
        $labels = [];
        foreach ($items as $item) {
            $labels[] = $item['label'];
            foreach ($item['children'] ?? [] as $child) {
                $labels[] = "{$item['label']} > {$child['label']}";
            }
        }
        $label = data_get($group, 'label', '');
        $groups[is_string($label) ? $label : ''] = $labels;
    }

    return $groups;
}

it('groups, sorts and nests what the user may open', function () {
    actingAs(user('admin'));
    $page = get('/studio/stories')->assertOk();
    propsOf($page, 'ResourcesIndexProps');

    expect(sidebarOf($page))->toBe([
        '' => ['About', 'Calendar'],
        'Newsroom' => ['New story', 'Posts', 'Posts > Users'],
        'Administration' => ['Site'],
        'Reports' => ['Analytics'],
    ])
        ->and($page->inertiaProps('panel.navigation.1.items'))->toBe([
            ['activePattern' => '/studio/stories/create', 'label' => 'New story', 'url' => 'http://localhost/studio/stories/create', 'icon' => 'file-plus', 'sort' => 1],
            ['activePattern' => '/studio/stories*', 'label' => 'Posts', 'url' => '/studio/stories', 'activeIcon' => 'file', 'children' => [
                ['activePattern' => '/studio/users*', 'label' => 'Users', 'url' => '/studio/users', 'icon' => 'users'],
            ], 'icon' => 'file-text'],
        ])
        ->and($page->inertiaProps('panel.navigation.2'))->toMatchArray(['label' => 'Administration', 'collapsed' => true, 'collapsible' => true, 'icon' => 'settings'])
        ->and($page->inertiaProps('panel.navigation.3.items.0.openUrlInNewTab'))->toBeTrue()
        ->and($page->inertiaProps('panel.sidebar'))->toBe(['collapsible' => 'offcanvas', 'width' => '18rem'])
        ->and($page->inertiaProps('panel.subNavigationPosition'))->toBe('top')
        ->and($page->inertiaProps('panel.withoutUnsavedChangesAlerts'))->toBeTrue()
        ->and($page->inertiaProps('panel.hasNavigationBadges'))->toBeTrue();

    Session::flush();
    actingAs(user('writer', 'writer@example.com'));
    expect(sidebarOf(get('/studio')))->toBe(['' => ['About'], 'Newsroom' => ['Posts', 'Posts > Users'], 'Administration' => ['Site'], 'Reports' => ['Analytics']]);
});

it('reads the badges once the page asks for them', function () {
    article();
    $page = actingAs(user('admin'))->get('/studio', ['X-Inertia' => 'true', 'X-Inertia-Version' => version('studio'), 'X-Inertia-Partial-Component' => 'Halogen/Dashboard', 'X-Inertia-Partial-Data' => 'navigationBadges'])->assertOk();

    expect($page->json('props.navigationBadges'))->toBe([
        '/studio/stories' => ['label' => '1', 'color' => 'warning'],
        '/studio/users' => ['label' => '2'],
        '/studio/about' => ['label' => 'beta'],
    ]);
});

it('reports a badge that fails and shows the others', function () {
    Exceptions::fake();
    Post::addGlobalScope('down', fn () => throw new RuntimeException('The posts are down.'));

    actingAs(user('admin'))->get('/studio', ['X-Inertia' => 'true', 'X-Inertia-Version' => version('studio'), 'X-Inertia-Partial-Component' => 'Halogen/Dashboard', 'X-Inertia-Partial-Data' => 'navigationBadges'])
        ->assertOk()
        ->assertJsonPath('props.navigationBadges', ['/studio/users' => ['label' => '1'], '/studio/about' => ['label' => 'beta']]);
    Exceptions::assertReported(RuntimeException::class);
    Exceptions::assertReportedCount(1);
})->after(fn () => Post::clearBootedModels());

it('sends the sidebar and the menu again only as they change', function () {
    $admin = user('admin');
    $first = pageOf(actingAs($admin)->get('/studio')->assertOk());
    $keys = array_keys(wire($first->onceProps ?? []));
    $visit = fn () => get('/studio/stories', ['X-Inertia' => 'true', 'X-Inertia-Version' => version('studio'), 'X-Inertia-Except-Once-Props' => implode(',', $keys)])->assertOk();

    expect($keys)->toHaveCount(3)
        ->and($visit()->json('props.panel'))->not->toHaveKeys(['navigation', 'creatableResources', 'userMenu'])->toHaveKey('path', '/studio');

    $admin->forceFill(['role' => 'editor'])->save();
    expect($visit()->json('props.panel'))->toHaveKeys(['navigation', 'userMenu']);
});

it('leads a cluster to its first page, and its pages to one another', function () {
    actingAs(user('admin'));
    get('/studio/site')->assertRedirect('/studio/site/settings');
    $list = get('/studio/site/tags')->assertOk();
    propsOf($list, 'ResourcesIndexProps');

    expect($list->inertiaProps('resource.slug'))->toBe('site/tags')
        ->and($list->inertiaProps('resource.breadcrumbs'))->toBe([['title' => 'Site', 'url' => '/studio/site']])
        ->and($list->inertiaProps('subNavigation'))->toBe([
            ['label' => 'Settings', 'url' => '/studio/site/settings'],
            ['label' => 'Tags', 'url' => '/studio/site/tags', 'isActive' => true],
        ])
        ->and(wire(pageOf($list)->deferredProps ?? []))->toBe(['default' => ['subNavigationBadges']]);
    $list->assertInertia(fn (AssertableInertia $page): AssertableInertia => $page->loadDeferredProps(fn (AssertableInertia $page): AssertableInertia => $page->where('subNavigationBadges', ['/studio/site/tags' => ['label' => '3']])->etc()));
    get('/studio/site/tags/'.article()->id.'/edit')->assertOk()->assertInertia(fn (AssertableInertia $page): AssertableInertia => $page->has('subNavigation', 2)->etc());
    get('/studio/tags')->assertNotFound();

    Session::flush();
    actingAs(user('writer', 'writer@example.com'));
    get('/studio/site')->assertRedirect('/studio/site/tags');
});

it('runs an action of the user menu, for those who may', function () {
    actingAs(user('admin'));
    $page = get('/studio')->assertOk();
    expect($page->inertiaProps('panel.userMenu.groups.0'))->toBe([['label' => 'Style guide', 'icon' => 'book-open', 'openUrlInNewTab' => true, 'url' => '/style-guide']])
        ->and($page->inertiaProps('panel.userMenu.groups.1.0'))->toMatchArray(['label' => 'Purge cache', 'color' => 'danger', 'icon' => 'trash'])
        ->and($page->inertiaProps('panel.userMenu.groups.1.0.action.name'))->toBe('purge-cache');
    from('/studio/stories')->post('/studio/user-menu/actions/purge-cache', ['store' => 'pages'])->assertRedirect('/studio/stories')->assertInertiaFlash('toasts.0.title', 'Purged pages');
    post('/studio/user-menu/actions/purge-cache', ['store' => 'attic'])->assertSessionHasErrors('store');
    post('/studio/user-menu/actions/purge-cache/form-state', ['field' => 'store'])->assertNotFound();
    post('/studio/user-menu/actions/other')->assertNotFound();
    get('/studio/user-menu')->assertNotFound();

    Session::flush();
    actingAs(user('editor', 'editor@example.com'));
    expect(get('/studio')->inertiaProps('panel.userMenu.groups'))->toHaveCount(1);
    post('/studio/user-menu/actions/purge-cache', ['store' => 'pages'])->assertForbidden();
});
