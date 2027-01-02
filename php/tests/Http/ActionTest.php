<?php

declare(strict_types=1);

use Halogen\Events\ActionRan;
use Halogen\Events\RecordCreated;
use Halogen\Events\RecordDeleted;
use Halogen\Events\ResourceActionRan;
use Halogen\Tests\DeskTestCase;
use Halogen\Tests\Fixtures\Desk\Assign;
use Halogen\Tests\Fixtures\Desk\AssignInput;
use Halogen\Tests\Fixtures\Models\Comment;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\Status;
use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Schema;
use Illuminate\Support\Facades\Session;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertDatabaseCount;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\postJson;

uses(DeskTestCase::class);

beforeEach(function () {
    Assign::$seen = [];
    config(['app.debug' => false]);
});

/**
 * @param  array<string, mixed>  $input
 * @return TestResponse<Response>
 */
function run(Post|string $on, string $action, array $input = [], string $version = '*'): TestResponse
{
    $path = $on instanceof Post ? "/desk/stories/{$on->id}/actions" : '/desk/stories/actions';

    return from('/desk/stories?search=rust')->json('POST', "{$path}/{$action}", $input, ['Accept' => 'text/html', 'If-Match' => $version, 'X-Inertia' => 'true', 'X-Inertia-Version' => version('desk')]);
}

/** @return array<string, mixed> */
function stateOf(Post $post): array
{
    /** @var array<string, mixed> */
    return data_get(wire(propsOf(get('/desk/stories'), 'ResourcesIndexProps')), "recordActions.{$post->id}");
}

it('shows each record the actions that it offers', function () {
    $post = article();
    actingAs(user('admin'));

    expect(stateOf($post))->toEqual([
        'publish' => [],
        'assign' => [],
        'retitle' => [
            'badge' => ['label' => (string) $post->id], 'color' => 'info', 'icon' => 'pencil', 'label' => 'Retitle Rust in production',
            'optimistic' => ['title' => 'Rust in production!'], 'version' => data_get(stateOf($post), 'retitle.version'),
        ],
        'export' => [],
        'visit' => [],
        'copy-author' => [],
        'read' => ['url' => "/blog/{$post->id}"],
        'view' => ['url' => "/desk/stories/{$post->id}"],
        'edit' => ['url' => "/desk/stories/{$post->id}/edit"],
        'delete' => [],
        'replicate' => [],
    ])->and(data_get(stateOf($post), 'retitle.version'))->toBeString();

    $post->forceFill(['status' => Status::Published, 'featured' => true])->save();
    expect(array_keys(stateOf($post)))->toBe(['assign', 'retitle', 'export', 'visit', 'copy-author', 'view', 'edit']);
});

it('explains a denial where the action says so, in place of what the record gives', function () {
    $post = article(['title' => 'Locked']);
    actingAs(user('admin'));
    expect(stateOf($post)['publish'])->toBe(['disabled' => true, 'tooltip' => 'The title is locked.']);

    Session::flush();
    actingAs(user('proofreader', 'proof@example.com'));
    $props = wire(propsOf(get('/desk/stories'), 'ResourcesIndexProps'));
    expect(stateOf($post))->toEqual([
        'publish' => ['disabled' => true, 'tooltip' => 'Proofreaders publish no posts.'],
        'assign' => ['authorizationNotification' => 'Proofreaders change no posts.'],
        'export' => [],
        'visit' => [],
        'read' => ['url' => "/blog/{$post->id}"],
        'view' => ['url' => "/desk/stories/{$post->id}"],
    ])
        ->and($props['actionStates'])->toBe(['sync-feed' => ['disabled' => true, 'tooltip' => 'Proofreaders write no posts.']]);
});

it('runs an action of the host on its record', function () {
    Event::fake([ActionRan::class]);
    $post = article();
    actingAs($admin = user('admin'));

    run($post, 'publish', ['published_at' => '2030-01-01T09:00:00Z', 'title' => 'Out'])->assertStatus(302)->assertRedirect('/desk/stories?search=rust');
    expect(toasted())->toBe(['status' => 'success', 'title' => 'Published.'])
        ->and($post->refresh()->only(['title', 'status']))->toBe(['title' => 'Out', 'status' => Status::Published])
        ->and($post->published_at?->toJSON())->toBe('2030-01-01T09:00:00.000000Z');
    Event::assertDispatched(ActionRan::class, fn (ActionRan $ran): bool => $ran->action === 'publish' && $ran->panel === 'desk' && $ran->actor === $admin->id
        && $ran->record->is($post) && $ran->changes['title'] === 'Out' && ! array_key_exists('author_id', $ran->changes));
});

it('refuses what the record hides, disables or keeps from the user, with its status', function () {
    $published = article(['status' => Status::Published]);
    $locked = article(['title' => 'Locked']);
    actingAs(user('admin'));
    foreach ([[$published, 'publish'], [$locked, 'publish'], [article(['featured' => true]), 'delete'], [article(['featured' => true]), 'replicate']] as [$post, $action]) {
        run($post, $action, ['title' => 'Out'])->assertForbidden()->assertJsonPath('component', 'Halogen/Error')->assertJsonPath('props.error.status', 403);
    }
    foreach ([[$locked, 'nope'], [$locked, 'read'], [$locked, 'publish-selected'], [$locked, 'schedule'], [article(['title' => 'Secret']), 'publish'], ['', 'publish'], ['', 'guidelines']] as [$on, $action]) {
        run($on, $action, ['title' => 'Out'])->assertNotFound();
    }

    Session::flush();
    actingAs(user('proofreader', 'proof@example.com'));
    run(article(), 'publish', ['title' => ''])->assertForbidden()->assertJsonPath('props.error.message', 'Proofreaders publish no posts.');
    run('', 'sync-feed')->assertForbidden();
    expect(Post::query()->where('title', 'Out')->exists())->toBeFalse();
});

it('asks again on the locked row, in the transaction', function () {
    $post = article();
    actingAs(user('admin'));
    $isChanged = false;
    // Another request publishes the post between the first look and the lock.
    DB::listen(function ($query) use ($post, &$isChanged): void {
        if (! $isChanged && str_contains($query->sql, 'select') && str_contains($query->sql, 'posts')) {
            $isChanged = true;
            Post::query()->whereKey($post->id)->update(['status' => 'published']);
        }
    });

    run($post, 'publish', ['title' => 'Out'])->assertForbidden();
    expect($isChanged)->toBeTrue()->and($post->refresh()->title)->toBe('Rust in production');
});

it('validates the fields of the modal, and takes no value of one that the user does not see', function () {
    $post = article(['fee' => 10]);
    $next = user('writer', 'next@example.com');
    actingAs(user('editor'));

    run($post, 'assign', ['token' => 's3cret', 'author_id' => 999])->assertSessionHasErrors(['author_id']);
    // Nothing keeps what the user typed.
    expect(str_contains((string) json_encode(Session::all()), 's3cret'))->toBeFalse();
    run($post, 'publish', ['published_at' => 'someday', 'title' => ''])->assertSessionHasErrors(['published_at', 'title']);

    run($post, 'assign', ['token' => 's3cret', 'author_id' => $next->id, 'fee' => 999, 'title' => 'Hacked'])->assertRedirect('/desk/stories?search=rust');
    expect(Assign::$seen)->toEqual([new AssignInput($next->id, 's3cret')])
        ->and($post->refresh()->only(['author_id', 'fee', 'title']))->toBe(['author_id' => $next->id, 'fee' => '10.00', 'title' => 'Rust in production'])
        ->and(Session::has('inertia.flash_data.toasts'))->toBeFalse();
    $fields = data_get(wire(propsOf(get('/desk/stories'), 'ResourcesIndexProps')), 'resource.table.recordActions.1.schema.*.name');
    expect($fields)->toBe(['author_id', 'token']);
});

it('answers a live validation without a run', function () {
    $post = article();
    actingAs(user('admin'));
    postJson("/desk/stories/{$post->id}/actions/publish", ['title' => 'Out'], ['Precognition' => 'true'])->assertNoContent();
    postJson("/desk/stories/{$post->id}/actions/publish", ['title' => ''], ['Precognition' => 'true'])->assertUnprocessable();
    postJson('/desk/stories/actions/sync-feed', ['url' => 'nope'], ['Precognition' => 'true'])->assertUnprocessable();
    postJson('/desk/stories/bulk-actions/digest', ['keys' => ['1'], 'input' => []], ['Precognition' => 'true'])->assertUnprocessable();
    expect($post->refresh()->status)->toBe(Status::Draft);
});

it('refuses a record that changed since, and limits the runs', function () {
    $post = article();
    actingAs(user('admin'));
    $version = data_get(stateOf($post), 'retitle.version');
    assert(is_string($version));

    run($post, 'retitle', version: $version)->assertRedirect('/desk/stories?search=rust');
    expect(toasted())->toBe(['status' => 'warning', 'title' => 'Done in part', 'body' => 'Done: Title. Not done: Feed (it is down).']);
    run($post, 'retitle', version: $version)->assertStatus(302);
    expect(toasted())->toBe(['status' => 'danger', 'title' => 'The post has changed. Reload and try again.'])->and($post->refresh()->title)->toBe('Rust in production!');

    run($post, 'retitle')->assertStatus(302);
    toasted();
    run($post, 'retitle')->assertStatus(429)->assertHeader('Retry-After')->assertJsonPath('component', 'Halogen/Error');
    expect($post->refresh()->title)->toBe('Rust in production!!');
    // The limit is the record's own.
    run(article(), 'retitle')->assertStatus(302);
});

it('leads where the run says', function (string $url, string $location) {
    $post = article();
    actingAs(user('admin'));
    run($post, 'visit', ['url' => "to|{$url}"])->assertStatus(302)->assertRedirect($location);
})->with([
    ['/desk/users', '/desk/users'],
    ['/desk/stories', '/desk/stories?search=rust'],
    ['/desk/stories?sort=title', '/desk/stories?sort=title'],
]);

it('leads to another site, to a new tab, or nowhere unsafe', function () {
    $post = article();
    actingAs(user('admin'));
    run($post, 'visit', ['url' => 'external|https://example.com/a'])->assertStatus(409)->assertHeader('X-Inertia-Location', 'https://example.com/a');
    run($post, 'visit', ['url' => 'tab|/blog/1'])->assertRedirect('/desk/stories?search=rust');
    expect(Session::get('inertia.flash_data.openUrl'))->toBe('/blog/1');
    Session::forget('inertia.flash_data');

    foreach (['javascript:alert(1)', "java\tscript:alert(1)", 'https://', 'data:text/html,x'] as $unsafe) {
        run($post, 'visit', ['url' => "to|{$unsafe}"])->assertStatus(500);
    }
    run($post, 'visit', ['url' => 'refuse|The desk is closed.'])->assertStatus(302);
    expect(toasted())->toBe(['status' => 'danger', 'title' => 'The desk is closed.']);
    run($post, 'visit', ['url' => 'break|secret detail'])->assertStatus(500)->assertDontSee('secret detail');
});

it('goes to the pages of the built-in actions, and deletes through its own', function () {
    Event::fake([RecordDeleted::class]);
    Schema::enableForeignKeyConstraints();
    [$post, $used] = [article(), article()];
    Comment::query()->forceCreate(['post_id' => $used->id, 'body' => 'Nice']);
    actingAs(user('admin'));

    run($post, 'edit')->assertRedirect("/desk/stories/{$post->id}/edit");
    run($post, 'view')->assertRedirect("/desk/stories/{$post->id}");
    run($used, 'delete')->assertStatus(302);
    expect(toasted()['title'])->toBe('Other records use it. Change those first.');
    run($post, 'delete')->assertRedirect('/desk/stories?search=rust');
    expect(toasted())->toBe(['status' => 'success', 'title' => 'Post deleted', 'body' => 'Rust in production'])->and(Post::query()->pluck('id')->all())->toBe([$used->id]);
    Event::assertDispatchedTimes(RecordDeleted::class, 1);
});

it('gives an action the ticked rows that the user reaches', function () {
    [$post, $other, $secret] = [article(), article(), article(['title' => 'Secret'])];
    actingAs(user('admin'));
    expect(array_column((array) data_get(wire(propsOf(get('/desk/stories'), 'ResourcesIndexProps')), 'resource.table.recordActions'), 'selectedRecordsField', 'name'))
        ->toBe(['copy-author' => 'posts']);

    run($post, 'copy-author', ['posts' => ["{$other->id}", $other->id, "{$secret->id}", '999', 'none', null]])->assertRedirect();
    expect(toasted()['title'])->toBe("To [{$other->id}]");
    run($post, 'copy-author', ['posts' => 4])->assertStatus(422);
    run($post, 'copy-author', ['posts' => range(1, 1001)])->assertStatus(422);
});

it('copies a record through its create', function () {
    Event::fake([RecordCreated::class]);
    $post = article(['title' => 'Rust', 'fee' => 12, 'settings' => ['a' => 1]]);
    actingAs(user('admin'));

    run($post, 'replicate')->assertRedirect('/desk/stories/'.($post->id + 1).'/edit');
    expect(toasted())->toMatchArray(['status' => 'success', 'title' => 'Post created', 'body' => 'Copy of Rust']);
    $copy = Post::query()->findOrFail($post->id + 1);
    // The form's values alone are copied: the settings have no field, and the fee's policy asks for a record.
    expect($copy->only(['title', 'author_id', 'fee', 'settings']))->toBe(['title' => 'Copy of Rust', 'author_id' => $post->author_id, 'fee' => null, 'settings' => null]);
    Event::assertDispatched(RecordCreated::class);

    run(article(['title' => 'A title of twenty..!']), 'replicate')->assertSessionHasErrors(['title']);
    assertDatabaseCount('posts', 3);

    Session::flush();
    actingAs(user('proofreader', 'proof@example.com'));
    run($post, 'replicate')->assertForbidden()->assertJsonPath('props.error.message', 'Proofreaders write no posts.');
    assertDatabaseCount('posts', 3);
});

it('opens a modal on its record', function () {
    $post = article();
    actingAs(user('admin'));
    $modal = fn (string $action, string $query = '') => getJson("/desk/stories/{$post->id}/action-modal?action={$action}{$query}");

    $modal('publish')->assertOk()->assertHeader('Cache-Control', 'no-store, private')->assertExactJson([
        'heading' => 'Publish Rust in production',
        'description' => 'Readers will see “Rust in production”.',
        'fill' => ['published_at' => null, 'title' => 'Rust in production'],
        'footerActions' => ['schedule' => []],
    ]);
    $modal('publish.schedule', '&input='.urlencode('{"title":"Soon","published_at":null}'))->assertOk()
        ->assertJsonPath('fill.title', 'Soon (soon)')->assertJsonPath('fill.published_at', '2030-01-01T09:00:00Z');
    $modal('publish.schedule', '&input='.urlencode('{"title":""}'))->assertUnprocessable();
    $modal('publish.schedule', '&input=nope')->assertBadRequest();
    $modal('nope')->assertNotFound();
    run($post, 'publish.schedule', ['title' => 'Soon', 'published_at' => '2031-01-01T09:00:00Z'])->assertStatus(302);
    expect($post->refresh()->published_at?->year)->toBe(2031);

    Session::flush();
    actingAs(user('proofreader', 'proof@example.com'));
    $modal('publish')->assertForbidden()->assertJsonPath('message', 'Proofreaders publish no posts.');
});

it('searches the options of a modal under the authorization of its run', function () {
    $post = article();
    actingAs($ada = user('admin'));
    $options = fn (string $action, string $field) => getJson("/desk/stories/{$post->id}/actions/{$action}/fields/{$field}/options?search=Ada");

    $options('assign', 'author_id')->assertOk()->assertJsonFragment(['value' => (string) $ada->id, 'label' => 'Ada Lovelace']);
    $options('assign', 'token')->assertNotFound();
    $options('nope', 'author_id')->assertNotFound();
    getJson('/desk/stories/actions/sync-feed/fields/url/options')->assertNotFound();
    getJson('/desk/stories/bulk-actions/digest/fields/url/options')->assertNotFound();

    Session::flush();
    actingAs(user('proofreader', 'proof@example.com'));
    $options('assign', 'author_id')->assertForbidden();
});

it('downloads a file once, for the user who ran the action', function () {
    $post = article();
    actingAs(user('admin'));
    $run = run($post, 'export', ['url' => 'a secret'])->assertStatus(409);
    $url = (string) $run->headers->get('X-Inertia-Location');
    $token = (string) preg_replace('~^.*/action-downloads/(\w+)\?.*$~', '$1', $url);
    $kept = Cache::get('halogen-download:'.hash('sha256', $token));
    expect(is_string($kept) && ! str_contains($kept, 'a secret'))->toBeTrue();

    get(str_replace('signature=', 'signature=0', $url))->assertForbidden();
    Session::flush();
    actingAs(user('admin', 'other@example.com'));
    get($url)->assertNotFound();
    Session::flush();
    actingAs(User::query()->where('email', 'ada@example.com')->firstOrFail());
    $file = get($url)->assertOk()->assertDownload('post.txt');
    expect($file->streamedContent())->toBe('Rust in production: a secret');
    get($url)->assertNotFound();
    // The limit counts the file, not the link to it.
    $again = run($post, 'export', ['url' => 'x'])->assertStatus(409);
    get((string) $again->headers->get('X-Inertia-Location'))->assertStatus(429);
});

it('downloads a file from the footer of another action', function () {
    $post = article(['title' => 'One']);
    actingAs(user('admin'));
    $url = (string) run($post, 'export.proof')->assertStatus(409)->headers->get('X-Inertia-Location');

    expect(get($url)->assertOk()->assertDownload('proof.txt')->streamedContent())->toBe('One');
});

it('downloads a file of no record, or goes back with the toast that says why there is none', function () {
    actingAs(user('admin'));
    $link = fn (): string => (string) run('', 'print-index', [])->assertStatus(409)->headers->get('X-Inertia-Location');
    $url = $link();
    from('/desk/stories/create')->get($url)->assertRedirect('/desk/stories/create');
    expect(toasted()['title'])->toBe('The desk is empty.');

    article(['title' => 'One']);
    expect(get($url = $link())->assertOk()->assertDownload('index.txt')->streamedContent())->toBe('One');
    get($url)->assertNotFound();
    $other = $link();
    Session::flush();
    actingAs(user('admin', 'other@example.com'));
    get($other)->assertNotFound();
});

it('runs an action of the resource on no record', function () {
    Event::fake([ResourceActionRan::class]);
    article();
    actingAs(user('admin'));
    $props = wire(propsOf($page = get('/desk/stories'), 'ResourcesIndexProps'));
    expect($props['headerActions'])->toHaveCount(2)
        ->and(data_get($props, 'headerActions.0'))->toMatchArray(['name' => 'sync-feed', 'countBadge' => true, 'resourceAction' => true])
        ->and(data_get($props, 'headerActions.1'))->toMatchArray(['name' => 'guidelines', 'resourceAction' => true])
        ->and($props['actionStates'])->toEqual(['sync-feed' => [], 'guidelines' => ['url' => 'https://example.com/guide']])
        ->and(array_key_exists('actionBadges', $props))->toBeFalse()
        ->and(data_get(pageOf($page), 'deferredProps.default'))->toBe(['actionBadges']);
    get('/desk/stories', ['X-Inertia' => 'true', 'X-Inertia-Version' => version('desk'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => 'actionBadges'])
        ->assertJsonPath('props.actionBadges', ['sync-feed' => ['label' => '1']]);

    run('', 'sync-feed', ['url' => 'nope'])->assertSessionHasErrors(['url']);
    run('', 'sync-feed', ['url' => 'https://example.com/feed'])->assertRedirect('/desk/stories?search=rust');
    expect(toasted()['title'])->toBe('Synced https://example.com/feed.');
    Event::assertDispatched(ResourceActionRan::class, fn (ResourceActionRan $ran): bool => ! str_contains((string) json_encode($ran), 'example.com'));
});

it('shows the actions of a page in its header', function () {
    $post = article();
    actingAs(user('admin'));
    $view = wire(propsOf(get("/desk/stories/{$post->id}"), 'ResourcesViewProps'));
    $edit = wire(propsOf(get("/desk/stories/{$post->id}/edit"), 'ResourcesEditProps'));

    expect(data_get($view, 'headerActions.0.name'))->toBe('publish')->and(data_get($view, 'headerActions.1.group.*.name'))->toBe(['preview'])
        ->and($view['actionStates'])->toBe(['publish' => [], 'preview' => ['url' => 'https://example.com/preview']])
        ->and(data_get($view, 'headerActions.0.keyBindings'))->toBe('mod+shift+p')
        ->and(data_get($edit, 'headerActions.*.name'))->toBe(['view', 'delete', 'sign', 'signed-export']);
    getJson("/desk/stories/{$post->id}/record-view")->assertOk()->assertJsonPath('record.title', 'Rust in production');
    getJson('/desk/stories/999/record-view')->assertNotFound();
});
