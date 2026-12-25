<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Post;
use Halogen\Redirects\Redirect;
use Halogen\Redirects\Status;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;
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
    $old = "/read/forge/{$post->slug}";

    $post->forceFill(['title' => 'A better headline'])->save();
    $post->forceFill(['title' => 'The best headline'])->save();

    expect(Redirect::query()->where('post_id', $post->id)->pluck('to_path', 'from_path')->all())->toBe([$old => '/read/forge/the-best-headline', '/read/forge/a-better-headline' => '/read/forge/the-best-headline']);

    $post->forceFill(['title' => 'A better headline'])->save();
    expect(Redirect::query()->where('from_path', '/read/forge/a-better-headline')->exists())->toBeFalse()
        ->and(Redirect::query()->where('from_path', $old)->value('to_path'))->toBe('/read/forge/a-better-headline');
    $post->delete();
    expect(Redirect::query()->where('post_id', $post->id)->exists())->toBeFalse();
});

it("refuses a new post the readers of another's old link", function () {
    actingAs(persona(Role::Editor));
    Redirect::query()->create(['from_path' => '/read/forge/autumn-party', 'to_path' => '/read/forge/spring-party']);

    postJson('/admin/forge/posts', ['title' => 'Autumn party'])->assertConflict();
    expect(Post::query()->where('slug', 'autumn-party')->exists())->toBeFalse();
});

it('keeps an old link as Check a link reads it', function () {
    actingAs(persona(Role::Editor));
    post('/admin/forge/website/redirects', ['from_path' => 'https://theforge.example/read/forge/Old/?utm_source=x', 'to_path' => '/read/forge/new', 'status' => 'found'])->assertSessionHasNoErrors();
    expect(Redirect::query()->where('from_path', '/read/forge/Old')->sole()->status)->toBe(Status::Found);

    patch('/admin/forge/website/check-link', ['link' => 'https://theforge.example/read/forge/Old#top'])->assertSessionHasNoErrors();
    $page = get('/admin/forge/website/check-link');
    expect(array_keys((array) $page->inertiaProps('iconNodes')))->toContain('settings', 'arrow-right-left', 'search')
        ->and($page->inertiaProps('record.answer'))->toBe('/read/forge/Old dẫn đến /read/forge/new, với mã 302');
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

it('names the post that kept each link, whose title the application reads', function () {
    actingAs(persona(Role::Editor));
    $post = Post::query()->where('publication_id', 1)->firstOrFail();
    Redirect::query()->delete();
    $kept = Redirect::query()->create(['post_id' => $post->id, 'from_path' => '/read/forge/old', 'to_path' => '/read/forge/new']);
    Redirect::query()->create(['from_path' => '/rss', 'to_path' => '/feed']);
    $page = get('/admin/forge/website/redirects')->assertOk();

    expect(collect((array) $page->inertiaProps('resource.table.columns'))->last())->toMatchArray(['name' => 'post', 'label' => 'Bài viết', 'placeholder' => 'Do biên tập viên thêm', 'toggledHiddenByDefault' => true]);
    $states = get('/admin/forge/website/redirects', ['X-Inertia' => 'true', 'X-Inertia-Version' => $page->inertiaPage()['version'], 'X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => 'lazyStates']);
    expect($states->json("props.lazyStates.{$kept->id}.post"))->toBe($post->title)
        ->and(array_filter((array) $states->json('props.lazyStates.*.post')))->toHaveCount(1);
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

/** @return list<string> The components that the page's hooks show. */
function hookedOn(string $path): array
{
    return array_values(array_filter(array_column((array) get($path)->assertOk()->inertiaProps('panel.renderHooks'), 'component'), is_string(...)));
}

/** @return TestResponse<Response> */
function hooksOf(string $path, string $component): TestResponse
{
    $version = get($path)->inertiaPage()['version'] ?? '';

    return get($path, ['X-Inertia' => 'true', 'X-Inertia-Version' => is_string($version) ? $version : '', 'X-Inertia-Partial-Component' => $component, 'X-Inertia-Partial-Data' => 'renderHookProps'])->assertOk();
}

it("says under a post's heading which old links lead to it", function () {
    actingAs(persona(Role::Editor));
    $post = Post::query()->where('publication_id', 1)->where('published', false)->firstOrFail();
    $old = "/read/forge/{$post->slug}";
    $post->forceFill(['title' => 'A better headline'])->save();

    $page = "/admin/forge/posts/{$post->id}/edit";
    get($page)->assertSee('/vendor/redirects/redirects.css', escape: false);
    expect(hookedOn($page))->toContain('RedirectsNotice', 'BrokenLinksNotice')
        ->and(hooksOf($page, 'Halogen/Resources/Edit')->json('props.renderHookProps'))->toContain([
            'postPath' => '/read/',
            'oldLinks' => [$old],
            'kept' => 'Bài đổi tên vẫn giữ liên kết :path cũ.',
            'oldLinksLead' => 'Liên kết cũ của bài này dẫn về đây: :links.',
        ]);
    get('/vendor/redirects/redirects-notice.js')->assertOk();
});

it('counts the links that lead nowhere for the editors, who download them', function () {
    get('/admin/redirects/broken-links')->assertRedirect('/admin/login');
    $slug = Post::query()->where('publication_id', 1)->valueOrFail('slug');
    assert(is_string($slug));
    Redirect::query()->create(['from_path' => '/read/forge/alive', 'to_path' => "/read/forge/{$slug}"]);
    Redirect::query()->create(['from_path' => '/read/forge/rust-weekly', 'to_path' => '/read/forge/rust-in-2027']);

    actingAs(persona(Role::Editor));
    expect(hooksOf('/admin/forge/website/check-link', 'Halogen/Pages/Show')->json('props.renderHookProps'))->toContain([
        'count' => 1,
        'url' => 'http://localhost/admin/redirects/broken-links',
        'lead' => '1 chuyển hướng không dẫn đến đâu',
        'download' => 'Tải danh sách về',
    ]);
    $list = get('/admin/redirects/broken-links')->assertOk()->assertDownload('broken-links.csv');
    expect($list->streamedContent())->toBe("from_path,to_path\n/read/forge/rust-weekly,/read/forge/rust-in-2027\n");
});

it('follows no stored address that the form refuses', function (string $address) {
    Redirect::query()->create(['from_path' => '/offer', 'to_path' => $address]);
    get('/offer')->assertNotFound();
})->with(['//elsewhere.example', '/\\elsewhere.example', "/\t/elsewhere.example", 'https://elsewhere.example']);

it("leaves the broken links to the editors' eyes", function () {
    actingAs(persona(Role::Viewer));
    get('/admin/redirects/broken-links')->assertForbidden();
    expect(hookedOn('/admin/forge/website/check-link'))->not->toContain('BrokenLinksNotice');
});
