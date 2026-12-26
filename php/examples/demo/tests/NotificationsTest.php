<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Post;
use App\Models\User;
use Illuminate\Support\Facades\Notification;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;
use function Pest\Laravel\patch;

/** @return array<mixed> The latest message that a user's bell keeps. */
function latestMessage(User $user): array
{
    return (array) $user->notifications()->firstOrFail()->getAttribute('data');
}

it('tells a writer in their language that an editor published their post, and nobody of their own', function () {
    $writer = persona(Role::Contributor);
    $writer->forceFill(['locale' => 'vi'])->save();
    $post = Post::query()->whereBelongsTo($writer)->where('published', false)->firstOrFail();
    actingAs($editor = persona(Role::Editor));
    from("/admin/forge/posts/{$post->id}/edit")->post("/admin/forge/posts/{$post->id}/actions/publish?version={$post->lock_version}")->assertRedirect()->assertSessionHasNoErrors();

    $message = latestMessage($writer);
    expect(data_get($message, 'title'))->toBe(trans('Published', locale: 'vi'))
        ->and(data_get($message, 'body'))->toBe($post->title)
        ->and(data_get($message, 'actions.0.url'))->toEndWith("/admin/forge/posts/{$post->id}/edit")
        ->and(data_get($message, 'actions.0.markAsRead'))->toBeTrue();
    $own = Post::query()->whereBelongsTo(persona(Role::Editor))->firstOrFail();
    $own->forceFill(['published' => false])->save();
    from('/admin/forge/posts')->post("/admin/forge/posts/{$own->id}/actions/publish?version={$own->lock_version}")->assertRedirect();
    expect($editor->notifications()->count())->toBe(0);
});

it('tells a writer that a post is theirs', function () {
    /** @var TestCase $this */
    Notification::fake();
    $post = Post::query()->whereBelongsTo(persona(Role::Contributor))->firstOrFail();
    actingAs(persona(Role::Editor));
    $author = persona(Role::Author);
    from('/admin/forge/posts')->post("/admin/forge/posts/{$post->id}/actions/change-author", ['user_id' => $author->id])->assertRedirect()->assertSessionHasNoErrors();

    $this->assertDatabaseNotificationSent($author, 'A post is yours');
});

it('tells the reviewer whom a post names, unless they chose themselves', function () {
    /** @var TestCase $this */
    Notification::fake();
    [$editor, $admin] = [persona(Role::Editor), persona(Role::Admin)];
    $post = Post::query()->whereBelongsTo(persona(Role::Contributor))->where('published', false)->whereNull('reviewer_id')->firstOrFail();
    actingAs($editor);
    $review = fn (User $reviewer) => patch("/admin/forge/posts/{$post->id}?version={$post->refresh()->lock_version}", ['title' => $post->title, 'stage' => 'in_review', 'reviewer_id' => $reviewer->id])->assertRedirect()->assertSessionHasNoErrors();

    $review($editor);
    $this->assertDatabaseNotificationNotSent($editor);
    $review($admin);
    $this->assertDatabaseNotificationSent($admin, 'You review a post');
});
