<?php

declare(strict_types=1);

use App\Admin\PostResource;
use App\Enums\Role;
use App\Models\Category;
use App\Models\Meetup;
use App\Models\Post;
use App\Models\Publication;
use App\Models\Subscriber;
use App\Models\User;
use App\Models\Venue;
use Halogen\Schema\Status;
use Halogen\Testing\HalogenPage;
use Illuminate\Support\Collection;
use Illuminate\Support\Facades\Hash;
use Illuminate\Support\Facades\Session;
use Inertia\Testing\AssertableInertia;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertDatabaseHas;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

const SCHEMAS = __DIR__.'/../../../../examples/forge/schemas';
const MAPS_SCHEMAS = __DIR__.'/../vendor/halogen/maps/php/resources/js/halogen';

it('boots with columns that its tables have', function () {
    TestCase::assertPanelBoots();
});

it('creates a record of each resource', function (string $slug, array $input) {
    actingAs(persona(Role::Admin));

    postJson("/admin/forge/{$slug}", $input)->assertStatus(302)->assertSessionHasNoErrors();
})->with([
    ['posts', ['title' => 'Hello']],
    ['comments', ['post_id' => 1, 'author_name' => 'Ada', 'author_email' => 'ada@example.net', 'body' => 'Thanks', 'status' => 'pending']],
    ['categories', ['name' => 'Hardware', 'slug' => 'hardware']],
    ['tags', ['name' => 'Zig', 'handle' => 'zig']],
    ['meetups', ['title' => 'Rust night', 'level' => 'open', 'starts_at' => '2027-03-01T11:00:00Z', 'ends_at' => '2027-03-01T13:00:00Z', 'venue_id' => 1, 'capacity' => 40, 'reserved_seats' => 4]],
    ['venues', ['name' => 'Hall', 'capacity' => 10, 'address' => '1 Le Loi', 'city' => 'Hue', 'country_code' => 'VN']],
    ['subscribers', ['email' => 'ada@example.net', 'first_name' => 'Ada']],
    ['issues', ['number' => 90, 'subject' => 'Spring']],
]);

it("gives a post to the writer who creates it, and keeps the others' out of their reach", function () {
    $writer = persona(Role::Author);
    actingAs($writer);

    postJson('/admin/forge/posts', ['title' => 'Hello from An', 'fee' => 900, 'user_id' => 1])->assertStatus(302);
    $created = Post::query()->latest('id')->firstOrFail();
    expect($created->user_id)->toBe($writer->id)->and($created->slug)->toBe('hello-from-an')->and($created->fee)->toBeNull();
    $another = Post::query()->whereNot('user_id', $writer->id)->firstOrFail();
    get("/admin/forge/posts/{$another->id}")->assertNotFound();
});

it('refuses a writer a change of a post that is out, and more drafts than one finishes', function () {
    $writer = persona(Role::Author);
    actingAs($writer);
    $published = Post::query()->whereBelongsTo($writer)->where('published', true)->firstOrFail();
    patchJson("/admin/forge/posts/{$published->id}", formOf("/admin/forge/posts/{$published->id}", ['title' => 'Rewritten']))->assertConflict();
    expect($published->refresh()->title)->not->toBe('Rewritten');

    $left = 20 - $writer->posts()->where('published', false)->count();
    foreach (range(1, $left) as $draft) {
        postJson('/admin/forge/posts', ['title' => "Draft {$draft}"])->assertStatus(302);
    }
    postJson('/admin/forge/posts', ['title' => 'One too many'])->assertConflict()->assertJsonPath('message', 'You have 20 drafts. Publish or delete one before starting another.');
});

it('refuses a post at an address that the title has', function () {
    actingAs(persona(Role::Editor));

    postJson('/admin/forge/posts', ['title' => 'TypeScript 6 in practice'])->assertConflict();
    expect(Post::query()->where('title', 'TypeScript 6 in practice')->count())->toBe(1);
});

it('saves a draft by itself without a toast, and keeps it from overwriting the save of a colleague', function () {
    /** @var TestCase $this */
    $post = Post::query()->whereBelongsTo(persona(Role::Author))->where('published', false)->whereNull('cover')->firstOrFail();
    $posts = $this->panel(tenant: Publication::query()->where('slug', 'forge')->firstOrFail())->resource(PostResource::class);
    actingAs(persona(Role::Author));
    $version = fn (): mixed => get("/admin/forge/posts/{$post->id}/edit")->assertInertia(fn (AssertableInertia $page) => $page->where('resource.autosave', 5000)->where('resource.formActionsAreSticky', true)->etc())->inertiaProps('record.version');

    $posts->autosave($post, ['title' => $post->title, 'excerpt' => 'Half', 'version' => $version()])->assertRedirect("/admin/forge/posts/{$post->id}/edit")->assertNotNotified();
    $mine = $version();
    Post::query()->whereKey($post->id)->update(['title' => 'Theirs', 'lock_version' => $post->refresh()->lock_version + 1]);
    $posts->autosave($post, ['title' => $post->title, 'excerpt' => 'Whole', 'version' => $mine])->assertNotNotified();

    expect(data_get(Session::get('inertia.flash_data'), 'conflict.theirs.title'))->toBe('Theirs')
        ->and($post->refresh()->excerpt)->toBe('Half');
});

it('refuses a change of an issue that its readers have', function () {
    actingAs(persona(Role::Editor)->forceFill(['locale' => 'en']));

    get('/admin/forge/issues/1/edit')->assertInertia(fn (AssertableInertia $page) => $page
        ->where('resource.form.locked', true)
        ->where('resource.form.components.0.heading', "This issue has been sent, so it can't change")
        ->etc());
    patchJson('/admin/forge/issues/1', ['number' => 1, 'subject' => 'Rewritten'])->assertConflict();
    patchJson('/admin/forge/issues/6', formOf('/admin/forge/issues/6', ['subject' => 'Rewritten']))->assertStatus(302);
});

it('dates a post that an editor publishes', function () {
    actingAs(persona(Role::Editor));

    patchJson('/admin/forge/posts/5', ['title' => 'TypeScript 6 in practice', 'published' => true])->assertStatus(302);
    expect(Post::query()->findOrFail(5)->published_at?->isToday())->toBeTrue();
});

it('invites a colleague to the title with a role, and a password that nobody knows', function () {
    actingAs(persona(Role::Admin));

    postJson('/admin/forge/staff', ['name' => 'Ada', 'email' => 'ada@example.net', 'role' => 'contributor', 'password' => 'chosen'])->assertStatus(302);
    $ada = User::query()->where('email', 'ada@example.net')->firstOrFail();
    expect($ada->role)->toBe(Role::Contributor)->and($ada->publications()->pluck('slug')->all())->toBe(['forge']);
    post('/admin/logout');
    post('/admin/login', ['email' => $ada->email, 'password' => 'chosen'])->assertSessionHasErrors('email');
});

it('keeps a colleague who still writes', function () {
    actingAs(persona(Role::Admin));
    $writer = persona(Role::Author);

    postJson("/admin/forge/staff/{$writer->id}/actions/delete")->assertConflict();
    expect($writer->fresh())->not->toBeNull();
});

it('lets no member in before they verify their address', function () {
    actingAs(User::query()->where('email', 'invited@example.com')->firstOrFail());

    get('/admin/forge')->assertRedirect('/admin/verify-email');
});

it('keeps a meetup on Hanoi time, and its stream key out of the page and the database', function () {
    actingAs(persona(Role::Moderator));

    postJson('/admin/forge/meetups', ['title' => 'Rust night', 'level' => 'open', 'starts_at' => '2027-03-01T11:30:00Z', 'ends_at' => '2027-03-01T13:00:00Z', 'online' => true, 'stream_url' => 'https://live.example.com', 'stream_key' => 'rtmp-key', 'venue_id' => 1])->assertStatus(302)->assertSessionHasNoErrors();
    $meetup = Meetup::query()->where('title', 'Rust night')->firstOrFail();
    expect($meetup->starts_at->toJSON())->toBe('2027-03-01T11:30:00.000000Z')
        ->and($meetup->stream_key)->toBe('rtmp-key')
        ->and($meetup->getRawOriginal('stream_key'))->not->toContain('rtmp-key')
        ->and($meetup->venue_id)->toBeNull();
    get("/admin/forge/meetups/{$meetup->id}/edit")->assertOk()->assertSee('Ho_Chi_Minh')->assertDontSee('rtmp-key');
});

it('refuses a value that another record of the title has', function (string $slug, array $input, string $field) {
    actingAs(persona(Role::Admin));

    postJson("/admin/forge/{$slug}", $input)->assertUnprocessable()->assertJsonValidationErrorFor($field);
})->with([
    ['categories', ['name' => 'News', 'slug' => 'news'], 'slug'],
    ['tags', ['name' => 'Rust', 'handle' => 'rust'], 'handle'],
    ['issues', ['number' => 1, 'subject' => 'Spring'], 'number'],
    ['staff', ['name' => 'Another', 'email' => 'editor@example.com'], 'email'],
]);

it('labels each enum in the lists, and keeps the confirmed readers first', function () {
    actingAs(persona(Role::Admin));

    foreach (['posts' => 'In review', 'comments' => 'Pending', 'meetups' => 'Workshop', 'subscribers' => 'Unsubscribed', 'issues' => 'Scheduled', 'staff' => 'Contributor'] as $slug => $label) {
        get("/admin/forge/{$slug}")->assertOk()->assertSee($label);
    }
    config(['inertia.testing.ensure_pages_exist' => false]);
    get('/admin/forge/subscribers')->assertInertia(fn (AssertableInertia $page) => $page->loadDeferredProps(fn (AssertableInertia $loaded) => $loaded->where('query.filters', ['confirmed_at' => '1', 'status' => 'subscribed'])->etc())->etc());
});

it('offers the writers alone to filter the posts by, the freelancers marked', function () {
    actingAs(persona(Role::Editor)->forceFill(['locale' => 'en']));
    $freelancer = persona(Role::Contributor);

    get('/admin/forge/posts')->assertInertia(function (AssertableInertia $page) use ($freelancer): void {
        $options = array_column((array) data_get($page->toArray(), 'props.filters'), 'options', 'name')['user'] ?? null;
        expect($options)->toHaveKey($freelancer->id, "{$freelancer->name} (freelance)")
            ->toHaveCount(User::query()->whereIn('role', [Role::Author, Role::Contributor])->count());
    });
});

it('changes the role of nobody, and a password that is typed twice', function () {
    actingAs(persona(Role::Admin));
    $writer = persona(Role::Author);
    $save = fn (array $input) => patchJson("/admin/forge/staff/{$writer->id}", ['name' => $writer->name, 'email' => $writer->email, 'role' => 'admin', ...$input]);

    $save(['password' => ''])->assertStatus(302);
    expect($writer->refresh()->role)->toBe(Role::Author)->and(Hash::check('password', $writer->password))->toBeTrue();
    $save(['password' => 'new-password', 'password_confirmation' => 'another'])->assertOnlyJsonValidationErrors('password');
    $save(['password' => 'new-password', 'password_confirmation' => 'new-password'])->assertStatus(302);
    expect(Hash::check('new-password', $writer->refresh()->password))->toBeTrue();
});

it('names a section once among the top ones', function () {
    actingAs(persona(Role::Admin));
    $write = fn (string $slug, array $input = []) => postJson('/admin/forge/categories', ['name' => 'News', 'slug' => $slug, ...$input]);

    $write('latest')->assertOnlyJsonValidationErrors(['name' => 'Another category already uses this name']);
    $write('admin', ['name' => 'Desk'])->assertOnlyJsonValidationErrors('slug');
    $write('Two Words', ['name' => 'Desk'])->assertOnlyJsonValidationErrors('slug');
    $write('tin-tức', ['name' => 'Tin tức'])->assertStatus(302);
});

it('keeps a tag, an address and an IP to their forms', function (string $slug, array $input, string $field) {
    actingAs(persona(Role::Admin));

    postJson("/admin/forge/{$slug}", $input)->assertUnprocessable()->assertJsonValidationErrorFor($field);
})->with([
    ['tags', ['name' => 'Web 3', 'handle' => 'web_3'], 'handle'],
    ['venues', ['name' => 'Hall', 'postal_code' => '12'], 'postal_code'],
    ['venues', ['name' => 'Hall', 'country_code' => 'FR'], 'country_code'],
    ['issues', ['number' => 91, 'subject' => 'Late', 'status' => 'scheduled', 'send_at' => '2020-01-01T00:00:00Z'], 'send_at'],
    ['issues', ['number' => 91, 'subject' => 'Late', 'status' => 'sent'], 'status'],
    ['posts', ['title' => 'Ready', 'stage' => 'ready'], 'excerpt'],
]);

it('stores the address of a reader in lower case', function () {
    actingAs(persona(Role::Admin));
    $add = fn (string $email) => postJson('/admin/forge/subscribers', ['email' => $email, 'first_name' => 'Ada', 'status' => 'pending']);

    $add(' Ada@Example.NET ')->assertStatus(302);
    assertDatabaseHas('subscribers', ['email' => 'ada@example.net']);
    $add('ADA@example.net')->assertOnlyJsonValidationErrors('email');
});

it('keeps the numbers and the dates of a meetup together', function (array $input, ?string $field) {
    actingAs(persona(Role::Moderator));
    $response = postJson('/admin/forge/meetups', [
        'title' => 'Rust night', 'level' => 'open', 'starts_at' => '2027-03-01T11:00:00Z', 'ends_at' => '2027-03-01T13:00:00Z', 'venue_id' => 1, 'capacity' => 40, ...$input,
    ]);

    $field === null ? $response->assertStatus(302) : $response->assertOnlyJsonValidationErrors($field);
})->with([
    'more sponsors than seats' => [['reserved_seats' => 41], 'reserved_seats'],
    'a late registration' => [['registration_closes_at' => '2027-03-01T11:15:00Z'], 'registration_closes_at'],
    'a paid entry without a price' => [['paid' => true], 'price'],
    'a price of odd dong' => [['paid' => true, 'price' => 50_500], 'price'],
    'a paid entry' => [['paid' => true, 'price' => 50_000], null],
    'a stream without https' => [['online' => true, 'stream_url' => 'http://live.example.com'], 'stream_url'],
    'a hashtag of two words' => [['hashtags' => ['rust', 'two words']], 'hashtags.1'],
    'a masterclass' => [['level' => 'masterclass'], 'level'],
]);

it('fills the room of the venue that a meetup moves to', function () {
    actingAs(persona(Role::Moderator));
    $venue = Venue::query()->firstOrFail();

    postJson('/admin/forge/meetups/form-state', ['action' => 'create', 'field' => 'venue_id', 'state' => ['title' => 'Rust night', 'venue_id' => $venue->id]])
        ->assertOk()->assertJsonPath('state.capacity', $venue->capacity);
});

it('shows the fields of an editor to a contributor, who cannot change them', function () {
    $contributor = persona(Role::Contributor);
    actingAs($contributor);
    $post = Post::query()->whereBelongsTo($contributor)->where('published', false)->firstOrFail();

    patchJson("/admin/forge/posts/{$post->id}", ['title' => $post->title, 'stage' => 'in_review', 'published' => true, 'reviewer_id' => $contributor->id])->assertStatus(302);
    expect($post->refresh()->published)->toBeFalse()->and($post->reviewer_id)->not->toBe($contributor->id);
});

it('files a post under its section, for verified staff to review', function () {
    actingAs(persona(Role::Editor));
    $post = Post::query()->findOrFail(5);
    $unverified = User::query()->whereNull('email_verified_at')->firstOrFail();
    $opinion = Category::query()->where('publication_id', $post->publication_id)->where('name', 'Opinion')->sole();
    $news = Category::query()->where('publication_id', $post->publication_id)->where('name', 'News')->sole();
    $child = Category::query()->where('parent_id', $news->id)->firstOrFail();
    $save = fn (array $values) => patchJson('/admin/forge/posts/5', ['title' => $post->title, ...$values]);

    $save(['category_id' => $opinion->id, 'subcategory_id' => $child->id])->assertOnlyJsonValidationErrors('subcategory_id');
    $save(['stage' => 'in_review', 'reviewer_id' => $unverified->id])->assertJsonValidationErrors('reviewer_id');
    $save(['category_id' => $news->id, 'subcategory_id' => $child->id])->assertRedirect();
    // Another section leaves the subsection behind.
    $save(['category_id' => $opinion->id])->assertOnlyJsonValidationErrors('subcategory_id');
    expect($post->refresh()->only('category_id', 'subcategory_id'))->toBe(['category_id' => $news->id, 'subcategory_id' => $child->id]);

    actingAs(persona(Role::Contributor));
    getJson('/admin/forge/posts/fields/subcategory_id/options?'.http_build_query(['parent' => $news->id]))->assertForbidden();
});

it('lists when an issue goes out on Hanoi time, and the meetups in the zone of the reader', function (Role $role, string $zone) {
    actingAs(persona($role));

    foreach (['meetups' => ['starts_at', null], 'issues' => ['send_at', 'Asia/Ho_Chi_Minh']] as $slug => [$column, $own]) {
        $page = (array) json_decode((string) json_encode(get("/admin/forge/{$slug}")->assertOk()->viewData('page')), true);
        $columns = data_get($page, 'props.resource.table.columns');
        expect(data_get($page, 'props.panel.timezone'))->toBe($zone)
            ->and(data_get(collect(is_array($columns) ? $columns : [])->firstWhere('name', $column), 'timezone'))->toBe($own);
    }
})->with([[Role::Editor, 'Asia/Ho_Chi_Minh'], [Role::Viewer, 'Europe/Berlin']]);

it('greets a guest in the language of the browser, and staff in their own', function () {
    get('/admin/login', ['Accept-Language' => 'vi-VN'])->assertSee('<html lang="vi"', escape: false);
    get('/admin/login', ['Accept-Language' => 'de'])->assertSee('<html lang="en"', escape: false);
    actingAs(persona(Role::Editor));
    get('/admin/forge/posts', ['Accept-Language' => 'en'])->assertSee('<html lang="vi"', escape: false);
});

it('saves the beats of a colleague, and takes no password for one who is invited', function () {
    actingAs(persona(Role::Admin));
    $sections = Category::query()->where('publication_id', 1)->limit(2)->get()->map(fn (Category $section): string => (string) $section->id);

    postJson('/admin/forge/staff', ['name' => 'Ha Vu', 'email' => 'ha@example.com', 'role' => 'author', 'categories' => $sections->all(), 'password' => 'chosen-by-an-admin', 'password_confirmation' => 'chosen-by-an-admin'])
        ->assertStatus(302)->assertSessionHasNoErrors();
    $invited = User::query()->where('email', 'ha@example.com')->firstOrFail();

    expect($invited->categories()->allRelatedIds()->all())->toEqualCanonicalizing($sections->all())
        ->and(Hash::check('chosen-by-an-admin', $invited->password))->toBeFalse();
});

it("shows a post's pages as tabs, and its header without them", function () {
    $post = Post::query()->where('published', true)->firstOrFail();
    $tabs = fn (string $page) => fn (AssertableInertia $shown) => $shown
        ->where('subNavigation', [
            ['label' => 'View', 'url' => "/admin/forge/posts/{$post->id}", 'icon' => 'eye', 'isActive' => $page === 'view'],
            ['label' => 'Edit', 'url' => "/admin/forge/posts/{$post->id}/edit", 'icon' => 'pencil', 'isActive' => $page === 'edit'],
            ['label' => 'Comments', 'url' => "/admin/forge/posts/{$post->id}/comments", 'icon' => 'message-square', 'isActive' => false],
            ['label' => 'Tags', 'url' => "/admin/forge/posts/{$post->id}/tags", 'icon' => 'tags', 'isActive' => false],
            ['label' => 'SEO preview', 'url' => "/admin/forge/posts/{$post->id}/seo-preview", 'icon' => 'search', 'isActive' => false],
        ])
        ->where('headerActions', fn (Collection $actions) => ! $actions->pluck('name')->contains($page === 'view' ? 'edit' : 'view'));

    actingAs(persona(Role::Editor)->forceFill(['locale' => 'en']));
    get("/admin/forge/posts/{$post->id}")->assertInertia($tabs('view'));
    get("/admin/forge/posts/{$post->id}/edit")->assertInertia($tabs('edit'));
});

it('puts the stage and the own posts beside the search of the posts', function () {
    actingAs(persona(Role::Editor));

    get('/admin/forge/posts')->assertInertia(fn (AssertableInertia $page) => $page
        ->where('resource.table.filters', fn (Collection $filters) => $filters->where('promoted', true)->pluck('name')->all() === ['stage', 'mine']));
});

it('shows each reader the facts of a post that they may see', function (Role $role, array $shown) {
    $post = Post::query()->whereNotNull('fee')->has('tags')->firstOrFail();
    actingAs(persona($role));

    $record = (array) get("/admin/forge/posts/{$post->id}")->assertOk()->inertiaProps('record');
    expect([array_key_exists('fee', $record), $record['user__name'], array_key_exists('content', $record)])->toBe([$shown[0], $shown[1] ? $post->user?->name : null, true]);
})->with([
    'an admin' => [Role::Admin, [true, true]],
    // A moderator has no staff list, which the author's name belongs to.
    'a moderator' => [Role::Moderator, [false, false]],
]);

it("shows a venue's door code to the community team alone, and its coordinates on the map", function () {
    $venue = Venue::query()->firstOrFail();
    foreach ([[Role::Moderator, true], [Role::Viewer, false]] as [$role, $isTeam]) {
        Session::flush();
        actingAs(persona($role));
        $page = get("/admin/forge/venues/{$venue->id}")->assertOk();
        HalogenPage::from($page)->assertCustomProps('MapsEntry', MAPS_SCHEMAS.'/maps-entry.schema.json');
        $record = (array) $page->inertiaProps('record');
        expect(array_key_exists('details', $record))->toBe($isTeam)->and($record['place'])->toBe(['lat' => $venue->latitude, 'lng' => $venue->longitude]);
    }
    Session::flush();
    actingAs(persona(Role::Moderator));
    HalogenPage::from(get("/admin/forge/venues/{$venue->id}/edit"))->assertCustomProps('MapsPicker', MAPS_SCHEMAS.'/maps-picker.schema.json');
});

it("reads a subscriber's editions by their names", function () {
    actingAs(persona(Role::Moderator));
    $subscriber = Subscriber::query()->whereJsonContains('interests', 'weekly')->firstOrFail();

    expect(get("/admin/forge/subscribers/{$subscriber->id}")->assertOk()->inertiaProps('record.editions'))->toContain('The Weekly Forge');
});

it('groups the desks in the sidebar, and counts what waits at them', function () {
    persona(Role::Editor)->forceFill(['locale' => 'en'])->save();
    actingAs(persona(Role::Editor));
    $page = get('/admin/forge/tags')->assertOk();
    /** @var list<array{label: string, items: list<array{label: string}>}> $groups */
    $groups = $page->inertiaProps('panel.navigation');

    expect(array_map(fn (array $group): array => [$group['label'], ...array_column($group['items'], 'label')], $groups))->toBe([
        ['Newsroom', 'Posts', 'Archived posts', 'New post', 'Comments', 'Media'],
        ['Events', 'Meetups', 'Venues', 'Topics', 'Photos'],
        ['Audience', 'Overview', 'Subscribers', 'Issues'],
        ['Administration', 'Staff', 'Website', 'Operations', 'Analytics', 'Search Console'],
        ['Assistant', 'Screens'],
    ])->and($page->inertiaProps('panel.navigation.0.items.0.children.0.label'))->toBe('Categories')
        ->and($page->inertiaProps('panel.navigation.0.items.2.activePattern'))->toBe('/admin/forge/posts/create');
});

it('tells whoever saves a live post that the readers see it', function () {
    /** @var TestCase $this */
    actingAs(persona(Role::Admin));
    foreach ([true, false] as $isLive) {
        $post = Post::query()->whereBelongsTo(magazine())->where('published', $isLive)->firstOrFail();
        $body = $isLive ? "{$post->title} is live: readers see this version now" : $post->title;

        $this->panel(tenant: magazine())->resource(PostResource::class)->update($post, formOf("/admin/forge/posts/{$post->id}"))->assertNotified(Status::Success, 'Post saved');
        expect(session('inertia.flash_data.toasts.0.body'))->toBe($body)
            ->and(session('inertia.flash_data.toasts.0.actions.0.url'))->toEndWith("/admin/forge/posts/{$post->id}");
    }
});

it("peeks at a comment's post in its own magazine alone, for those who may view it", function () {
    $peeks = fn (): Collection => collect((array) get('/admin/forge/comments?tab=all')->assertOk()->inertiaProps('records.data'))->pluck('$cells.post__title.peek')->filter();
    actingAs(persona(Role::Admin));
    $url = $peeks()->first();
    assert(is_string($url));
    expect(parse_url($url, PHP_URL_PATH))->toMatch('#^/admin/forge/posts/\d+/peek$#');
    getJson($url)->assertOk()->assertJsonCount(3, 'infolist.components')->assertJsonMissingPath('infolist.components.0.suffixAction');
    $other = Post::query()->whereRelation('publication', 'slug', '!=', 'forge')->firstOrFail();
    getJson("/admin/forge/posts/{$other->id}/peek")->assertNotFound();

    Session::flush();
    actingAs(persona(Role::Contributor));
    expect($peeks())->toBeEmpty();
    getJson($url)->assertForbidden();
});

it('files a section under any at the top but its own branch', function () {
    actingAs(persona(Role::Editor));
    $category = fn (string $slug): Category => Category::query()->where('publication_id', 1)->where('slug', $slug)->firstOrFail();
    $save = fn (string $slug, ?int $parent) => patchJson("/admin/forge/categories/{$slug}", ['name' => $category($slug)->name, 'slug' => $slug, 'parent_id' => $parent]);
    $news = $category('news');
    $below = Category::query()->where('parent_id', $news->id)->firstOrFail();

    $offered = array_column((array) getJson('/admin/forge/categories/fields/parent_id/options?record=news')->assertOk()->json(), 'value');
    expect($offered)->not->toBeEmpty()
        ->and(in_array((string) $news->id, $offered, true))->toBeFalse();
    // News has sections of its own, which under another would be a third level.
    foreach ([$news->id, $below->id, $category('tutorials')->id, 424_242] as $refused) {
        $save('news', $refused)->assertJsonValidationErrorFor('parent_id');
    }

    $opinion = $category('opinion');
    $save('opinion', $below->id)->assertJsonValidationErrorFor('parent_id');
    $save('opinion', $news->id)->assertRedirect();
    expect($opinion->refresh()->parent_id)->toBe($news->id);
    $save('opinion', null)->assertRedirect();
    expect($opinion->refresh()->parent_id)->toBeNull();
});
