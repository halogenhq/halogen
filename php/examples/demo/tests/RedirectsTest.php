<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Post;
use Halogen\Redirects\Redirect;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

it('brings what the panel boots with', function () {
    TestCase::assertPluginConforms('redirects');
    TestCase::assertPluginConforms('headline-notice', base_path('../../../examples/forge/plugins/headline-notice/resources/js/halogen'));
});

it('keeps the old link of a post whose headline an editor changes', function () {
    actingAs(persona(Role::Editor));
    $post = Post::query()->where('publication_id', 1)->where('published', false)->firstOrFail();
    $old = "/read/forge/{$post->slug}";
    $kept = fn (): array => Redirect::of($post)->pluck('to_path', 'from_path')->all();

    $post->forceFill(['title' => 'A better headline'])->save();
    $post->forceFill(['title' => 'The best headline'])->save();
    expect($kept())->toBe([$old => '/read/forge/the-best-headline', '/read/forge/a-better-headline' => '/read/forge/the-best-headline']);

    $post->forceFill(['title' => 'A better headline'])->save();
    expect($kept())->toBe([$old => '/read/forge/a-better-headline', '/read/forge/the-best-headline' => '/read/forge/a-better-headline']);
    $post->delete();
    expect($kept())->toBe([]);
});

it('tells two old links apart that differ by case alone', function () {
    actingAs(persona(Role::Editor));
    Redirect::query()->delete();
    foreach (['/read/forge/banh-mi', '/read/forge/Banh-mi', '/read/forge/bánh-mì'] as $path) {
        Redirect::query()->create(['from_path' => $path, 'to_path' => '/read/forge/new']);
    }
    $paths = fn (string $query): mixed => data_get(get("/admin/forge/website/redirects?{$query}")->inertiaProps('records'), 'data.*.from_path');

    expect($paths('search=Banh'))->toBe(['/read/forge/Banh-mi'])
        ->and($paths('search='.rawurlencode('bánh')))->toBe(['/read/forge/bánh-mì'])
        ->and($paths('sort=from_path'))->toBe(['/read/forge/Banh-mi', '/read/forge/banh-mi', '/read/forge/bánh-mì']);
});

it('leaves the redirects to those who manage them', function (Role $role, int $list, int $store) {
    actingAs(persona($role));

    get('/admin/forge/website/redirects')->assertStatus($list);
    get('/admin/forge/website/missing-pages')->assertStatus($list);
    postJson('/admin/forge/website/redirects', ['from_path' => '/a', 'to_path' => '/b', 'status' => 'temporary'])->assertStatus($store);
})->with([
    [Role::Editor, 200, 302],
    [Role::Viewer, 200, 403],
    [Role::Author, 403, 403],
]);

it('answers a reader once an editor adds the redirect', function () {
    actingAs(persona(Role::Editor));
    post('/admin/forge/website/redirects', ['from_path' => 'https://theforge.example/about-us/?ref=footer', 'to_path' => '/about', 'status' => 'permanent'])->assertSessionHasNoErrors();

    get('/about-us?ref=mail')->assertStatus(301)->assertHeader('Location', '/about?ref=mail');
});

it("says under a post's heading which old links lead to it", function () {
    actingAs(persona(Role::Editor));
    $post = Post::query()->where('publication_id', 1)->where('published', false)->firstOrFail();
    $old = "/read/forge/{$post->slug}";
    $post->forceFill(['title' => 'A better headline'])->save();

    $page = get("/admin/forge/posts/{$post->id}/edit")->assertOk()->assertSee('/vendor/headline-notice/headline-notice.css', escape: false);
    expect(array_column($page->inertiaProps('panel.renderHooks'), 'component'))->toContain('HeadlineNotice')
        ->and(data_get($page->inertiaPage(), 'props.pageHookProps'))->toContain([
            'postPath' => '/read/',
            'oldLinks' => [$old],
            'kept' => 'Bài đổi tên vẫn giữ liên kết :path cũ.',
            'oldLinksLead' => 'Liên kết cũ của bài này dẫn về đây: :links.',
        ]);
    get('/vendor/headline-notice/banner.js')->assertOk();
});
