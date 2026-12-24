<?php

declare(strict_types=1);

use App\Enums\CommentStatus;
use App\Enums\Role;
use App\Enums\Visibility;
use App\Events\CommentPosted;
use App\Models\Comment;
use App\Models\Post;
use App\Models\PublicationSettings;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\Event;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\postJson;
use function Pest\Laravel\withServerVariables;

/** @param array<string, mixed> $attributes */
function published(array $attributes = []): Post
{
    $post = Post::query()->whereBelongsTo(magazine())->firstOrFail();
    $post->forceFill([
        'title' => 'Async Rust in production',
        'excerpt' => 'What a year of Tokio taught one team.',
        'content' => '<h2>The runtime held</h2><p>Three services moved in a quarter.</p>',
        'published' => true,
        'published_at' => now()->subHour(),
        'expires_on' => null,
        'visibility' => Visibility::Public,
        'comments_enabled' => true,
        ...$attributes,
    ])->save();

    return $post;
}

it('leads the writers and the staff from the home page to their logins', function () {
    get('/')->assertOk()->assertSee(['/login', '/admin/login', '/style-guide'], false);
    get('/login')->assertOk()->assertSee(['/write/register', '/admin/login'], false);
});

it('opens the house style from the menu of whoever writes', function (Role $role, bool $writes) {
    get('/style-guide')->assertOk()->assertSee('House style');
    actingAs(persona($role));
    $urls = data_get(get('/admin/forge')->assertOk()->inertiaProps(), 'panel.userMenu.groups.*.*.url');
    expect(in_array('/style-guide', (array) $urls, true))->toBe($writes);
})->with([[Role::Editor, true], [Role::Author, true], [Role::Viewer, false], [Role::Admin, false]]);

it("shows a public post under its title's slug and its own", function () {
    $post = published(['expires_on' => today()]);
    get('/read/forge/async-rust-in-production')->assertOk()
        ->assertSee('<title>Async Rust in production · The Forge</title>', false)
        ->assertSee('What a year of Tokio taught one team.')
        ->assertSee("By {$post->user?->name}")
        ->assertSee('<h2>The runtime held</h2><p>Three services moved in a quarter.</p>', false);
    get('/read/anvil/async-rust-in-production')->assertNotFound();
    get('/read/nowhere/async-rust-in-production')->assertNotFound();
    get('/forge/posts/async-rust-in-production')->assertNotFound();
});

it('finds no post that the public may not read', function (string $attribute, mixed $value) {
    $post = published();
    $post->forceFill([$attribute => is_string($value) ? Date::parse($value) : $value])->save();
    get('/read/forge/async-rust-in-production')->assertNotFound();
    postJson("/posts/{$post->id}/comments", ['author_name' => 'Mai', 'author_email' => 'mai@example.com', 'body' => 'Hi'])->assertNotFound();
})->with([
    'a draft' => ['published', false],
    "the members'" => ['visibility', Visibility::Members],
    'a private one' => ['visibility', Visibility::Private],
    'one for later' => ['published_at', '+1 hour'],
    'one past its last day' => ['expires_on', 'yesterday'],
]);

it('finds no post under a key that is no number', function () {
    postJson('/posts/first/comments', ['author_name' => 'Mai', 'author_email' => 'mai@example.com', 'body' => 'Hi'])->assertNotFound();
});

it("carries the publisher's JSON-LD, which no value breaks out of", function () {
    published();
    $settings = PublicationSettings::current();
    $settings->forceFill(['structured_data' => null])->save();
    get('/read/forge/async-rust-in-production')->assertDontSee('application/ld+json', false);
    $settings->forceFill(['structured_data' => '{"@type":"NewsMediaOrganization","name":"The Forge</script><script>alert(1)</script>"}'])->save();
    get('/read/forge/async-rust-in-production')
        ->assertSee('<script type="application/ld+json">{"@type":"NewsMediaOrganization","name":"The Forge\u003C/script\u003E\u003Cscript\u003Ealert(1)\u003C/script\u003E"}</script>', false)
        ->assertDontSee('<script>alert(1)', false);
});

it("keeps a reader's comment for a moderator, and tells the title's queue", function () {
    Event::fake([CommentPosted::class]);
    $post = published();
    withServerVariables(['REMOTE_ADDR' => '203.0.113.7']);
    postJson("/posts/{$post->id}/comments", ['author_name' => 'Mai', 'author_email' => 'Mai@Example.com', 'body' => 'Does this hold on 1.85?'])
        ->assertCreated()->assertExactJson(['status' => 'pending']);
    $comment = Comment::query()->latest('id')->firstOrFail();
    expect($comment->only('post_id', 'status', 'author_email', 'ip_address'))
        ->toBe(['post_id' => $post->id, 'status' => CommentStatus::Pending, 'author_email' => 'mai@example.com', 'ip_address' => '203.0.113.7']);
    Event::assertDispatched(fn (CommentPosted $event): bool => $event->broadcastOn()->name === 'private-comments.forge' && $event->broadcastWith() === ['comment' => $comment->id]);

    postJson("/posts/{$post->id}/comments", ['author_name' => '', 'author_email' => 'mai', 'body' => str_repeat('a', 10_001)])
        ->assertJsonValidationErrors(['author_name', 'author_email', 'body']);
    $post->forceFill(['comments_enabled' => false])->save();
    postJson("/posts/{$post->id}/comments", ['author_name' => 'Mai', 'author_email' => 'mai@example.com', 'body' => 'Hi'])->assertNotFound();
});

it('fills the login of a public demo alone', function () {
    get('/admin/login')->assertOk()->assertDontSee('test@example.com');
    config(['services.demo.login_email' => 'test@example.com', 'services.demo.login_password' => 'password']);
    expect((array) data_get(get('/admin/login')->assertOk()->inertiaProps(), 'form.components.*.default'))->toContain('test@example.com', 'password');
});
