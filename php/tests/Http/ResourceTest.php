<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Events\RecordCreated;
use Halogen\Events\RecordDeleted;
use Halogen\Events\RecordUpdated;
use Halogen\Http\RecordValues;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Schema\Absent;
use Halogen\Table\Column;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Admin\PostResource;
use Halogen\Tests\Fixtures\Models\Comment;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\PanelTestCase;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Exceptions;
use Illuminate\Support\Facades\Schema;
use Illuminate\Support\Facades\Session;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertDatabaseCount;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\patch;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

uses(PanelTestCase::class);

it('lists the records with what the user may do to each', function () {
    $ada = user('editor');
    $own = article(['author_id' => $ada->id, 'fee' => 120]);
    $other = article(['title' => 'Go in production', 'fee' => 90]);
    $props = wire(propsOf(actingAs($ada)->get('/admin/posts'), 'ResourcesIndexProps'));

    expect(data_get($props, 'records.data.0'))->toEqual([
        'id' => $own->id, 'title' => 'Rust in production', 'published_at' => null, 'fee' => '120.00', 'featured' => false, 'author__name' => 'Ada Lovelace',
    ])
        // The policy shows a fee to its author.
        ->and(array_key_exists('fee', (array) data_get($props, 'records.data.1')))->toBeFalse()
        ->and($props['can'])->toBe([$own->id => ['view', 'update'], $other->id => ['view', 'update']])
        ->and(data_get($props, "recordActions.{$own->id}"))->toBe(['edit' => ['url' => "/admin/posts/{$own->id}/edit"]])
        ->and($props['canCreate'])->toBeTrue()
        ->and(data_get($props, 'panel.navigation.0.items.0'))->toBe(['activePattern' => '/admin/posts*', 'label' => 'Posts', 'url' => '/admin/posts'])
        ->and(data_get($props, 'panel.creatableResources'))->toBe([['modelLabel' => 'post', 'url' => '/admin/posts/create']]);
});

it('describes the resource by the rules of the contract', function () {
    article();
    $resource = wire(propsOf(actingAs(user('admin'))->get('/admin/posts'), 'ResourcesIndexProps')->resource);

    expect(data_get($resource, 'table.columns.*.component'))->toBe(['TextColumn', 'TextColumn', 'TextColumn', 'TextColumn', 'IconColumn'])
        ->and(data_get($resource, 'table.columns.*.name'))->toBe(['title', 'author__name', 'published_at', 'fee', 'featured'])
        ->and(data_get($resource, 'table.columns.*.label'))->toBe(['Title', 'Author', 'Published at', 'Fee', 'Featured'])
        ->and(data_get($resource, 'table.columns.*.card'))->toBe(['title', 'meta', 'meta', null, null])
        ->and(data_get($resource, 'form.components.0'))->toEqual(['component' => 'TextInput', 'label' => 'Title', 'name' => 'title', 'required' => true, 'maxLength' => 120])
        ->and(data_get($resource, 'form.components.1'))->toEqual(['component' => 'Select', 'label' => 'Author', 'name' => 'author_id', 'required' => true, 'relationship' => ['titleAttribute' => 'name']]);
});

it('reads the records of a page with their relations in a fixed number of queries', function () {
    foreach (range(1, 12) as $number) {
        article(['title' => "Post {$number}"]);
    }
    actingAs(user());
    $count = function (string $url): int {
        DB::flushQueryLog();
        get($url)->assertOk();

        return count(DB::getQueryLog());
    };
    // The first sort reads the table's columns, and the cache keeps them.
    get('/admin/posts');
    DB::enableQueryLog();

    expect($count('/admin/posts'))->toBe(4)->and($count('/admin/posts?page=2&per_page=25&search=post&sort=author__name'))->toBe(4);
    $props = wire(propsOf(get('/admin/posts?page=2&per_page=11'), 'ResourcesIndexProps'));
    expect(data_get($props, 'records.per_page'))->toBe(10)->and(data_get($props, 'records.data'))->toHaveCount(2)->and(data_get($props, 'query.page'))->toBe(2);
});

it('sends the resource once, and again to a user who sees more of it', function () {
    article();
    $key = fn (string $role): ?string => array_find(array_keys(wire(actingAs(user($role, "{$role}@example.com"))->get('/admin/posts', ['X-Inertia' => 'true', 'X-Inertia-Version' => version()])->json('onceProps'))), fn (int|string $key): bool => str_starts_with((string) $key, 'resource:'));
    $editor = $key('editor');
    Session::flush();
    $admin = $key('admin');

    expect($editor === $admin)->toBeFalse();
    get('/admin/posts', ['X-Inertia' => 'true', 'X-Inertia-Version' => version(), 'X-Inertia-Except-Once-Props' => $admin])->assertJsonMissingPath('props.resource');
    get('/admin/posts', ['X-Inertia' => 'true', 'X-Inertia-Version' => version(), 'X-Inertia-Except-Once-Props' => $editor])->assertJsonPath('props.resource.slug', 'posts');
});

it("leads to no record outside the resource's query", function () {
    $freelancer = user('freelancer');
    $own = article(['author_id' => $freelancer->id]);
    $featured = article(['featured' => true]);
    $other = article(['title' => 'Unseen']);
    actingAs($freelancer);

    expect(data_get(wire(propsOf(get('/admin/posts'), 'ResourcesIndexProps')), 'records.data.*.id'))->toBe([$own->id, $featured->id]);
    get("/admin/posts/{$featured->id}/edit")->assertOk();
    get("/admin/posts/{$other->id}")->assertNotFound()->assertDontSee('Unseen')->assertDontSee('Models');
    get("/admin/posts/{$other->id}/edit")->assertNotFound();
    patchJson("/admin/posts/{$other->id}", ['title' => 'Taken'])->assertNotFound();
    postJson("/admin/posts/{$other->id}/actions/delete")->assertNotFound();
    get('/admin/posts/1abc')->assertNotFound();
    expect($other->refresh()->title)->toBe('Unseen');
});

it('asks the policy before each page and each write', function () {
    $post = article();
    actingAs(user('proofreader'));

    get('/admin/posts/create')->assertForbidden();
    get("/admin/posts/{$post->id}/edit")->assertForbidden();
    postJson('/admin/posts', ['title' => 'x', 'author_id' => $post->author_id])->assertForbidden()->assertJsonPath('message', 'Proofreaders write no posts.');
    patchJson("/admin/posts/{$post->id}", ['title' => 'x'])->assertForbidden();
    postJson("/admin/posts/{$post->id}/actions/delete")->assertForbidden();
    from("/admin/posts/{$post->id}")->patch("/admin/posts/{$post->id}", ['title' => 'x'], ['X-Inertia' => 'true'])->assertStatus(303)->assertRedirect("/admin/posts/{$post->id}")
        ->assertSessionHas('inertia.flash_data.toasts', [['status' => 'danger', 'title' => 'Proofreaders change no posts.']]);
    propsOf(get("/admin/posts/{$post->id}"), 'ResourcesViewProps');
    assertDatabaseCount('posts', 1);

    Session::flush();
    $props = actingAs(user('guest-writer', 'guest@example.com'))->get('/admin');
    get('/admin/posts')->assertForbidden();
    $panel = data_get(wire(propsOf($props, 'DashboardProps')), 'panel');
    expect(data_get($panel, 'navigation'))->toBe([])->and(data_get($panel, 'userMenu'))->toBe([]);
});

it('creates a record, and leads to its page', function () {
    Event::fake([RecordCreated::class]);
    $ada = user();
    propsOf(actingAs($ada)->get('/admin/posts/create'), 'ResourcesCreateProps');
    $answer = post('/admin/posts', ['title' => 'Hello', 'author_id' => $ada->id], ['X-Inertia' => 'true']);
    $post = Post::query()->sole();

    $answer->assertStatus(302)->assertRedirect("/admin/posts/{$post->id}/edit")->assertSessionHas('inertia.flash_data.toasts', [[
        'status' => 'success', 'title' => 'Post created', 'actions' => [['label' => 'View', 'name' => 'view', 'requiresConfirmation' => false, 'url' => "/admin/posts/{$post->id}"]], 'body' => 'Hello',
    ]]);
    Event::assertDispatched(fn (RecordCreated $event): bool => $event->panel === 'admin' && $event->record->is($post) && $event->actor === $ada->id && $event->changes['title'] === 'Hello');
    post('/admin/posts?_another=1', ['title' => 'Again', 'author_id' => $ada->id])->assertRedirect('/admin/posts/create');
});

it('keeps a record where the application fails to hear of it', function () {
    Exceptions::fake();
    Event::listen(RecordCreated::class, fn () => throw new RuntimeException('The mailer is down.'));
    $ada = user();

    actingAs($ada)->post('/admin/posts', ['title' => 'Hello', 'author_id' => $ada->id], ['X-Inertia' => 'true'])->assertRedirect('/admin/posts/'.Post::query()->sole()->id.'/edit');
    Exceptions::assertReported(fn (RuntimeException $failure): bool => $failure->getMessage() === 'The mailer is down.');
});

it('writes only the fields that the user sees', function () {
    $ada = user();
    $other = article(['author_id' => user('writer', 'writer@example.com')->id, 'fee' => 10]);
    actingAs($ada);

    postJson('/admin/posts', ['title' => 'Hello', 'author_id' => $ada->id, 'featured' => true, 'settings' => ['x' => 1], 'id' => 99, 'fee' => 500])->assertStatus(302);
    $post = Post::query()->where('title', 'Hello')->sole();
    expect([$post->featured, $post->settings, $post->fee, $post->id === 99])->toBe([false, null, null, false]);

    patchJson("/admin/posts/{$other->id}", ['title' => $other->title, 'author_id' => $other->author_id, 'fee' => 900, 'featured' => true])->assertStatus(302);
    expect($other->refresh()->fee)->toBe('10.00')->and($other->featured)->toBeFalse();
    $props = wire(propsOf(get("/admin/posts/{$other->id}/edit"), 'ResourcesEditProps'));
    expect(array_keys((array) $props['record']))->toEqualCanonicalizing(['id', 'title', 'author_id', '$version'])
        ->and(data_get($props, 'resource.form.components.*.name'))->toBe(['title', 'author_id'])
        ->and($props['optionLabels'])->toBe(['author_id' => 'Ada Lovelace']);
});

it('refuses what the rules refuse', function (array $input, string $field) {
    $ada = user('admin');
    actingAs($ada);

    postJson('/admin/posts', [...['title' => 'Hello', 'author_id' => $ada->id], ...$input])->assertStatus(422)->assertJsonValidationErrors([$field]);
    from('/admin/posts/create')->post('/admin/posts', [...['title' => 'Hello', 'author_id' => $ada->id], ...$input], ['X-Inertia' => 'true'])->assertRedirect('/admin/posts/create')->assertSessionHasErrors($field);
    assertDatabaseCount('posts', 0);
})->with([
    'a blank title' => [['title' => ''], 'title'],
    'a long title' => [['title' => str_repeat('x', 121)], 'title'],
    'a list for a title' => [['title' => ['x']], 'title'],
    'an author who does not exist' => [['author_id' => 999], 'author_id'],
    'an author by text' => [['author_id' => '1 or 1=1'], 'author_id'],
    "a checkbox's text for a toggle" => [['featured' => 'on'], 'featured'],
]);

it('writes nothing for a save that names no version', function () {
    /** @var PanelTestCase $this */
    $this->withoutHeader('If-Match');
    config(['app.debug' => true]);
    $post = article(['title' => 'Rust']);
    actingAs(user('admin'));
    $sent = ['title' => 'Go', 'author_id' => $post->author_id, 'version' => '*'];

    patchJson("/admin/posts/{$post->id}", $sent)->assertStatus(428)->assertExactJson(['message' => 'This page is out of date, so nothing was changed. Reload it and try again.']);
    from("/admin/posts/{$post->id}/edit")->patch("/admin/posts/{$post->id}", $sent, ['X-Inertia' => 'true'])
        ->assertStatus(303)->assertRedirect("/admin/posts/{$post->id}/edit")->assertInertiaFlash('toasts.0.status', 'danger');
    patchJson("/admin/posts/{$post->id}", ['title' => ''], ['Precognition' => 'true'])->assertJsonValidationErrors(['title']);
    expect($post->refresh()->title)->toBe('Rust');
});

it('saves the fields that the page sends, from the version that it read', function () {
    Event::fake([RecordUpdated::class]);
    $post = article(['fee' => 10]);
    actingAs($admin = user('admin'));
    $version = data_get(wire(propsOf(get("/admin/posts/{$post->id}/edit"), 'ResourcesEditProps')), 'record.$version');

    $save = fn (string $title, mixed $version) => from("/admin/posts/{$post->id}/edit")->patch("/admin/posts/{$post->id}", ['title' => $title, 'author_id' => $post->author_id], ['X-Inertia' => 'true', 'If-Match' => $version]);
    $save('First', $version)->assertStatus(303)->assertRedirect("/admin/posts/{$post->id}/edit")->assertSessionHas('inertia.flash_data.toasts.0.title', 'Post saved');
    $save('Second', $version)->assertStatus(303)->assertRedirect("/admin/posts/{$post->id}/edit")
        ->assertSessionHas('inertia.flash_data.conflict.theirs.title', 'First');

    patchJson("/admin/posts/{$post->id}", ['title' => 'First', 'author_id' => $post->author_id, 'fee' => 'much'])->assertStatus(422)->assertJsonValidationErrors(['fee']);
    expect($post->refresh()->title)->toBe('First')->and($post->fee)->toBe('10.00');
    Event::assertDispatchedTimes(RecordUpdated::class, 1);
    Event::assertDispatched(fn (RecordUpdated $event): bool => $event->changes['title'] === 'First' && ! isset($event->changes['fee']) && $event->actor === $admin->id);
});

it('saves a page that was open as the application\'s key rotated', function () {
    $post = article();
    actingAs(user('admin'));
    $version = data_get(wire(propsOf(get("/admin/posts/{$post->id}/edit"), 'ResourcesEditProps')), 'record.$version');
    config(['app.previous_keys' => [config('app.key')], 'app.key' => 'base64:'.base64_encode(str_repeat('n', 32))]);

    patch("/admin/posts/{$post->id}", ['title' => 'Kept', 'author_id' => $post->author_id], ['X-Inertia' => 'true', 'If-Match' => $version])->assertSessionMissing('inertia.flash_data.conflict');
    expect($post->refresh()->title)->toBe('Kept');
});

it('writes nothing for a live validation', function () {
    $post = article();
    actingAs(user());

    patch("/admin/posts/{$post->id}", ['title' => 'x', 'author_id' => $post->author_id], ['Precognition' => 'true'])->assertNoContent()->assertHeader('Precognition-Success', 'true');
    post('/admin/posts', ['title' => 'x', 'author_id' => $post->author_id], ['Precognition' => 'true'])->assertNoContent();
    expect($post->refresh()->title)->toBe('Rust in production');
    assertDatabaseCount('posts', 1);
});

it('deletes a record that no other holds', function () {
    Event::fake([RecordDeleted::class]);
    Schema::enableForeignKeyConstraints();
    [$post, $held] = [article(), article()];
    Comment::query()->forceCreate(['post_id' => $held->id, 'body' => 'Nice']);
    actingAs(user('admin'));

    postJson("/admin/posts/{$held->id}/actions/delete")->assertConflict()->assertJsonPath('message', 'Other records use it. Change those first.');
    from("/admin/posts/{$post->id}/edit")->post("/admin/posts/{$post->id}/actions/delete")->assertStatus(302)->assertRedirect('/admin/posts');
    from('/admin/posts?page=2')->post("/admin/posts/{$post->id}/actions/delete")->assertNotFound();
    assertDatabaseCount('posts', 1);
    Event::assertDispatched(fn (RecordDeleted $event): bool => $event->record->is($post));
});

it('sends the title apart from the values that lack its column', function () {
    $post = article();
    app()->instance(PanelDefinition::class, app(Panels::class)->get('admin'));
    $row = fn (Column ...$columns) => app(RecordValues::class)->row(app(PanelResources::class)->get(PostResource::class), $post, array_values($columns));

    expect($row()->title)->toBe('Rust in production')
        ->and($row(TextColumn::make((new Columns(Post::class))->title))->title)->toBe(Absent::Property);
});

it('renders the HTML of a column that loads after the page where another shows its value', function () {
    $post = article(['title' => '<p class="lead">Nightly</p>']);
    app()->instance(PanelDefinition::class, app(Panels::class)->get('admin'));
    $column = TextColumn::computed('title', fn (Post $post): string => $post->title)->html()->lazy();

    $row = app(RecordValues::class)->row(app(PanelResources::class)->get(PostResource::class), $post, [$column], carried: ['title']);

    expect(json_decode((string) json_encode($row), associative: true))->toHaveKey('title', '<p>Nightly</p>');
});
