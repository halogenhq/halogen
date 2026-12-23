<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Post;
use Halogen\Redirects\Redirect;
use Halogen\Redirects\Status;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\patch;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

it('brings what the panel boots with', function () {
    TestCase::assertPluginConforms('redirects');
});

it('keeps the old link of a post whose headline an editor changes', function () {
    actingAs(persona(Role::Editor));
    $post = Post::query()->where('publication_id', 1)->where('published', false)->firstOrFail();
    $old = "/posts/{$post->slug}";

    $post->forceFill(['title' => 'A better headline'])->save();
    $post->forceFill(['title' => 'The best headline'])->save();

    expect(Redirect::query()->where('post_id', $post->id)->pluck('to_path', 'from_path')->all())->toBe([$old => '/posts/the-best-headline', '/posts/a-better-headline' => '/posts/the-best-headline']);

    $post->forceFill(['title' => 'A better headline'])->save();
    expect(Redirect::query()->where('from_path', '/posts/a-better-headline')->exists())->toBeFalse()
        ->and(Redirect::query()->where('from_path', $old)->value('to_path'))->toBe('/posts/a-better-headline');
    $post->delete();
    expect(Redirect::query()->where('post_id', $post->id)->exists())->toBeFalse();
});

it("refuses a new post the readers of another's old link", function () {
    actingAs(persona(Role::Editor));
    Redirect::query()->create(['from_path' => '/posts/autumn-party', 'to_path' => '/posts/spring-party']);

    postJson('/admin/forge/posts', ['title' => 'Autumn party'])->assertConflict();
    expect(Post::query()->where('slug', 'autumn-party')->exists())->toBeFalse();
});

it('keeps an old link as Check a link reads it', function () {
    actingAs(persona(Role::Editor));
    post('/admin/forge/website/redirects', ['from_path' => 'https://theforge.example/posts/Old/?utm_source=x', 'to_path' => '/posts/new', 'status' => 'found'])->assertSessionHasNoErrors();
    expect(Redirect::query()->where('from_path', '/posts/Old')->sole()->status)->toBe(Status::Found);

    patch('/admin/forge/website/check-link', ['link' => 'https://theforge.example/posts/Old#top'])->assertSessionHasNoErrors();
    $page = get('/admin/forge/website/check-link');
    expect(array_keys((array) $page->inertiaProps('iconNodes')))->toContain('settings', 'arrow-right-left', 'search')
        ->and($page->inertiaProps('record.answer'))->toBe('/posts/Old dẫn đến /posts/new, với mã 302.');
});

it('leaves the links to those who keep them', function (Role $role, int $list, int $store) {
    actingAs(persona($role));

    get('/admin/forge/website/redirects')->assertStatus($list);
    postJson('/admin/forge/website/redirects', ['from_path' => '/a', 'to_path' => '/b', 'status' => 'found'])->assertStatus($store);
})->with([
    [Role::Editor, 200, 302],
    [Role::Viewer, 200, 403],
    [Role::Author, 403, 403],
]);
