<?php

declare(strict_types=1);

use Halogen\Accounts\AccountProblems;
use Halogen\Http\Middleware\AdmitMember;
use Halogen\Panel;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Kiosk\FlyerStore;
use Halogen\Tests\Fixtures\Models\Comment;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\ProgrammeTestCase;
use Illuminate\Routing\Route;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Route as Routes;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\call;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\postJson;

uses(ProgrammeTestCase::class);

const POLL = ['X-Inertia' => 'true', 'X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => 'records'];

/** @return list<string> */
function openNow(string $page): array
{
    return array_values(array_map(strval(...), array_filter((array) data_get(get($page)->inertiaProps('panel.navigation'), '*.items.*.label'), is_string(...))));
}

it('shows a guest the list alone, with nothing that runs or is kept for a user', function () {
    $post = article(['status' => 'published', 'fee' => 120]);
    article(['status' => 'draft']);

    $props = wire(propsOf(get('/programme/posts'), 'ResourcesIndexProps'));

    expect(data_get($props, 'records.data.*.id'))->toBe([$post->id])
        ->and(data_get($props, 'records.data.0'))->not->toHaveKey('fee')
        ->and(data_get($props, 'resource.table.columns.*.name'))->toBe(['title', 'featured'])
        ->and(data_get($props, 'resource.table.columns.0'))->not->toHaveKey('action')
        ->and(data_get($props, 'records.data.0.$cells.featured.disabled'))->toBeTrue()
        ->and(data_get($props, 'resource.table.filters.*.name'))->toBe(['status'])
        ->and(data_get($props, 'resource.table.filters.0.options'))->toBeEmpty()
        ->and(data_get($props, 'resource.table.recordActions'))->toBeEmpty()
        ->and(data_get($props, 'resource.table.toolbarActions'))->toBeEmpty()
        ->and(data_get($props, 'resource.table'))->not->toHaveKeys(['exporter', 'importer'])
        ->and($props)->toMatchArray(['headerActions' => [], 'actionStates' => [], 'canCreate' => false, 'savedViews' => null, 'recordVersions' => null, 'headerWidgets' => [], 'footerWidgets' => []])
        ->and($props)->not->toHaveKey('subNavigation')
        ->and(array_filter((array) $props['recordActions']))->toBe([])
        ->and($props['can'])->toEqual([$post->id => ['view']])
        ->and(data_get($props, 'auth.user'))->toBeNull()
        ->and($props['panel'])->not->toHaveKeys(['broadcasting', 'globalSearch', 'databaseNotifications', 'userMenu', 'creatableResources', 'assistant']);
});

it('shows a guest a record, without what the policy keeps for a user', function () {
    $post = article(['status' => 'published', 'fee' => 120]);
    Comment::query()->forceCreate(['post_id' => $post->id, 'body' => 'First!']);

    $page = get("/programme/posts/{$post->id}");
    $page->assertDontSee('120.00');
    $props = wire(propsOf($page, 'ResourcesViewProps'));
    expect(data_get($props, 'record.title'))->toBe('Rust in production')
        ->and((array) $props['optionLabels'])->toBe([])
        ->and($props)->toMatchArray(['headerActions' => [], 'relationManagers' => [], 'headerWidgets' => [], 'footerWidgets' => []])
        ->and($props)->not->toHaveKeys(['subNavigation', 'hasActivity', 'activity', 'discussion', 'aiAccess']);

    foreach (["/programme/posts/{$post->id}/record-view", "/programme/posts/{$post->id}/expansion"] as $url) {
        getJson($url)->assertOk()->assertSee('Rust in production')->assertDontSee('120.00');
    }
});

it('closes every other route of the panel to a guest, whatever the policy says', function () {
    $post = article(['status' => 'published']);
    Comment::query()->forceCreate(['post_id' => $post->id, 'body' => 'First!']);
    FlyerStore::print('launch');
    $open = ['programme/posts', 'programme/posts/{record}', 'programme/posts/{record}/record-view', 'programme/posts/{record}/expansion',
        'programme/comments', 'programme/comments/{record}', 'programme/comments/{record}/record-view', 'programme/comments/{record}/expansion'];
    $closed = array_filter(Routes::getRoutes()->getRoutes(), fn (Route $route): bool => array_any($route->gatherMiddleware(), fn (mixed $middleware): bool => is_string($middleware) && str_starts_with($middleware, AdmitMember::class.':halogen.programme'))
        && ! ($route->methods()[0] === 'GET' && in_array($route->uri(), $open, true)));
    expect(count($closed))->toBeGreaterThan(100);

    foreach ($closed as $route) {
        $uri = str_replace(['{conversation}', '{screen}', '{call}'], ['01JGQ5V8Z0000000000000000A', '01JGQ5V8Z0000000000000000A', 'call-1-1'], $route->uri());
        $url = '/'.preg_replace('/\{\w+\??\}/', (string) $post->id, $uri);
        Cache::flush();
        $answer = call($route->methods()[0], $url);
        expect($answer->getStatusCode())->toBe(302, "{$route->methods()[0]} {$url}")
            ->and($answer->headers->get('Location'))->toEndWith('/programme/login')
            ->and(call($route->methods()[0], $url, server: ['HTTP_ACCEPT' => 'application/json'])->getStatusCode())->toBe(401, "{$route->methods()[0]} {$url}");
    }
    expect(Post::query()->count())->toBe(1);
});

it('closes the programs and the channels to a guest', function () {
    getJson('/programme/api/v1/posts')->assertUnauthorized();
    postJson('/programme/mcp', ['jsonrpc' => '2.0', 'id' => 1, 'method' => 'tools/list'])->assertUnauthorized();
    postJson('/programme/broadcasting/auth', ['channel_name' => 'private-halogen.programme.posts', 'socket_id' => '1.2'])->assertUnauthorized();
});

it('asks a guest to log in where the policy takes a user, without telling whether the record is there', function () {
    $author = article(['status' => 'published'])->author_id;

    foreach (['/programme', '/programme/users', "/programme/users/{$author}", '/programme/users/404', '/programme/flyers', '/programme/flyers/launch', '/programme/posts/lenses/open'] as $url) {
        get($url)->assertRedirect('/programme/login');
    }
    get('/programme/users', POLL + ['X-Inertia-Version' => version('programme')])->assertUnauthorized()->assertExactJson(['message' => 'Unauthenticated.']);
});

it('asks a guest to log in for a record that the policy keeps from them, and keeps the page of a poll', function () {
    $kept = article(['title' => 'For the staff', 'status' => 'published']);

    get("/programme/posts/{$kept->id}")->assertRedirect('/programme/login');
    getJson("/programme/posts/{$kept->id}/record-view")->assertUnauthorized();
    get('/programme/posts', POLL + ['X-Inertia-Version' => version('programme')])->assertOk()->assertJsonCount(1, 'props.records.data');
    get('/programme/posts/'.article(['status' => 'draft'])->id)->assertNotFound();

    actingAs(user('admin'));
    get("/programme/posts/{$kept->id}")->assertOk();
});

it('finds nothing for a guest through a search that takes the user', function () {
    Comment::query()->forceCreate(['post_id' => article()->id, 'body' => 'First']);

    expect(data_get(get('/programme/comments')->inertiaProps('records'), 'data'))->toHaveCount(1)
        ->and(data_get(get('/programme/comments?search=First')->inertiaProps('records'), 'data'))->toBe([]);
    actingAs(user('admin'));
    expect(data_get(get('/programme/comments?search=First')->inertiaProps('records'), 'data'))->toHaveCount(1);
});

it('lists in the sidebar of a guest what they may open', function () {
    article(['status' => 'published']);

    foreach (['/programme/login', '/programme/posts'] as $page) {
        expect(openNow($page))->toBe(['Posts', 'Comments', 'Website', 'Newsletter']);
    }
    actingAs($user = user('admin'));
    expect(openNow('/programme/posts'))->toBe(['Posts', 'Users', 'Comments', 'Flyers', 'Website', 'Newsletter', 'Handbook', 'My page', 'My posts', 'Screens'])
        ->and(data_get(get('/programme/posts')->inertiaProps('panel.navigation'), '*.items.*.url'))->toContain('http://localhost/programme/posts?'.http_build_query(['filter' => ['author' => $user->id]]));
});

it('asks every guest of another panel to log in, and has no sidebar for them', function () {
    get('/kiosk/flyers')->assertRedirect('/kiosk/login');
    expect(get('/kiosk/login')->inertiaProps('panel'))->not->toHaveKey('navigation');
});

it('refuses to boot a panel with tenants that is open to guests', function () {
    expect(AccountProblems::of(Panel::make('forge')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)->guestAccess()->definition()))
        ->toBe(['guestAccess(): the [forge] panel has tenants, and a guest belongs to no tenant.']);
});
