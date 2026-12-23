<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Meetup;
use App\Models\Post;
use App\Models\User;
use Inertia\Testing\AssertableInertia;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

function persona(Role $role): User
{
    return User::query()->where('role', $role)->oldest('id')->firstOrFail();
}

it('boots with columns that its tables have', function () {
    TestCase::assertPanelBoots();
});

it('creates a record of each resource', function (string $slug, array $input) {
    actingAs(persona(Role::Admin));

    postJson("/admin/forge/{$slug}", $input)->assertStatus(302)->assertSessionHasNoErrors();
})->with([
    ['posts', ['title' => 'Hello']],
    ['comments', ['post_id' => 1, 'author_name' => 'Ada', 'author_email' => 'ada@example.net', 'body' => 'Thanks']],
    ['categories', ['name' => 'Hardware', 'slug' => 'hardware']],
    ['tags', ['name' => 'Zig', 'handle' => 'zig']],
    ['meetups', ['title' => 'Rust night', 'starts_at' => '2027-03-01T11:00:00Z', 'venue_id' => 1, 'capacity' => 40, 'reserved_seats' => 4]],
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
    patchJson("/admin/forge/posts/{$published->id}", ['title' => 'Rewritten'])->assertConflict();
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

it('refuses a change of an issue that its readers have', function () {
    actingAs(persona(Role::Editor));

    patchJson('/admin/forge/issues/1', ['number' => 1, 'subject' => 'Rewritten'])->assertConflict();
    patchJson('/admin/forge/issues/6', ['number' => 6, 'subject' => 'Rewritten'])->assertStatus(302);
});

it('dates a post that an editor publishes', function () {
    actingAs(persona(Role::Editor));

    patchJson('/admin/forge/posts/5', ['title' => 'TypeScript 6 in practice', 'published' => true])->assertStatus(302);
    expect(Post::query()->findOrFail(5)->published_at?->isToday())->toBeTrue();
});

it('invites a colleague to the title as an author whose password nobody knows', function () {
    actingAs(persona(Role::Admin));

    postJson('/admin/forge/staff', ['name' => 'Ada', 'email' => 'ada@example.net', 'role' => 'admin', 'password' => 'chosen'])->assertStatus(302);
    $ada = User::query()->where('email', 'ada@example.net')->firstOrFail();
    expect($ada->role)->toBe(Role::Author)->and($ada->publications()->pluck('slug')->all())->toBe(['forge']);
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

    get('/admin/forge')->assertForbidden();
});

it('keeps a meetup on Hanoi time, and its stream key out of the page and the database', function () {
    actingAs(persona(Role::Moderator));

    postJson('/admin/forge/meetups', ['title' => 'Rust night', 'starts_at' => '2027-03-01T11:30:00Z', 'online' => true, 'stream_url' => 'https://live.example.com', 'stream_key' => 'rtmp-key', 'venue_id' => 1])->assertStatus(302)->assertSessionHasNoErrors();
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
    get('/admin/forge/subscribers')->assertInertia(fn (AssertableInertia $page) => $page->where('query.filters', ['confirmed_at' => '1', 'status' => 'subscribed'])->etc());
});

it('offers the writers alone to filter the posts by, the freelancers marked', function () {
    actingAs(persona(Role::Editor));
    $freelancer = persona(Role::Contributor);

    get('/admin/forge/posts')->assertInertia(function (AssertableInertia $page) use ($freelancer): void {
        $options = array_column((array) data_get($page->toArray(), 'props.filters'), 'options', 'name')['user'] ?? null;
        expect($options)->toHaveKey($freelancer->id, "{$freelancer->name} (freelance)")
            ->toHaveCount(User::query()->whereIn('role', [Role::Author, Role::Contributor])->count());
    });
});
