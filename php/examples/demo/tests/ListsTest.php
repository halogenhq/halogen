<?php

declare(strict_types=1);

use App\Admin\CategoryResource;
use App\Admin\PostResource;
use App\Enums\Role;
use App\Enums\Stage;
use App\Models\Category;
use App\Models\Post;
use App\Models\Publication;
use App\Models\User;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Columns;
use Halogen\Schema\ListLayout;
use Illuminate\Support\Collection;
use Inertia\Testing\AssertableInertia;
use Tests\TestCase;

use function Pest\Laravel\get;
use function Pest\Laravel\post;

it('keeps a post on its stage when the board refuses the move', function () {
    /** @var TestCase $this */
    actAs(Role::Editor);
    $post = Post::query()->where('stage', Stage::InReview)->firstOrFail();
    $post->forceFill(['excerpt' => null])->save();
    $stage = (new Columns(Post::class))->stage;
    $posts = forge($this)->resource(PostResource::class);

    $posts->updateColumn($stage, 'ready', $post)->assertInvalid('excerpt');
    expect($post->refresh()->stage)->toBe(Stage::InReview);

    $post->forceFill(['excerpt' => 'What it is about.'])->save();
    $posts->updateColumn($stage, 'ready', $post)->assertSaved();
    expect($post->refresh()->stage)->toBe(Stage::Ready);
});

it('lets a board member read the posts and write nothing from their list', function () {
    /** @var TestCase $this */
    actAs(Role::Viewer);
    $posts = forge($this)->resource(PostResource::class);

    $posts->query('layout', ListLayout::Board->value)->index()->assertCanSeeTableRecords(Post::query()->where('stage', Stage::Draft)->firstOrFail());
    $posts->index()->assertRecordActionHidden(EditAction::class, 58);
    $posts->updateColumn((new Columns(Post::class))->comments_enabled, false, Post::query()->firstOrFail())->assertForbidden();
});

it('puts a section where the editor drops it', function () {
    /** @var TestCase $this */
    actAs(Role::Editor);
    $sections = fn (?string $under): array => Category::query()->where('publication_id', 1)->where('parent_id', $under === null ? null : Category::query()->where('publication_id', 1)->where('slug', $under)->value('id'))->orderBy('position')->pluck('slug')->all();
    $categories = forge($this)->resource(CategoryResource::class);

    $categories->move('opinion', before: 'news')->assertSaved();
    expect($sections(null))->toBe(['opinion', 'news', 'tutorials']);
    $categories->move('releases', under: 'tutorials')->assertSaved();
    expect($sections('tutorials'))->toBe(['databases', 'web', 'releases'])->and($sections('news'))->toBe(['industry']);
});

it('opens the comments of a moderator on their own view', function () {
    actAs(Role::Moderator);

    get('/admin/forge/comments')->assertRedirect('/admin/forge/comments?group=&tab=spam');
    get('/admin/forge/comments?group=&tab=spam')->assertInertia(fn (AssertableInertia $page) => $page->where('groups', null)->etc());
});

it('ranks the writers of the last 90 days for the editors', function () {
    actAs(Role::Editor);
    Post::query()->update(['published_at' => now()->subYear()]);
    [$busy, $other] = [User::query()->where('role', Role::Author)->firstOrFail(), User::query()->where('role', Role::Contributor)->firstOrFail()];
    $forge = Publication::query()->where('slug', 'forge')->firstOrFail();
    $write = fn (User $writer, int $posts) => Post::query()->whereBelongsTo($forge)->where('published', true)->whereYear('published_at', now()->subYear()->year)->limit($posts)->get()
        ->each(fn (Post $post) => $post->forceFill(['user_id' => $writer->id, 'published_at' => now()])->save());
    $write($other, 1);
    $write($busy, 2);

    get('/admin/forge/staff/lenses/top-writers')->assertOk()->assertInertia(fn (AssertableInertia $page) => $page
        ->where('records.data.0.id', $busy->id)->where('records.data.0.recent_posts_count', 2)
        ->where('records.data.1.id', $other->id)->has('records.data', 2));
});

it('keeps old posts on a shelf that creates none', function () {
    actAs(Role::Admin);

    get('/admin/forge/archived-posts')->assertOk()->assertInertia(fn (AssertableInertia $page) => $page
        ->where('canCreate', false)
        ->where('heading.subheading', 'Published more than 90 days ago')
        ->where('records.data', fn (Collection $posts): bool => $posts->isNotEmpty() && Post::query()->whereKey($posts->pluck('id'))->where('published_at', '>=', now()->subDays(90))->doesntExist()));
    get('/admin/forge/posts')->assertInertia(fn (AssertableInertia $page) => $page->missing('heading.subheading'));
    get('/admin/forge/archived-posts/create')->assertNotFound();
    post('/admin/forge/archived-posts', ['title' => 'New'])->assertNotFound();
});

it('leads with the issues that nobody scheduled', function () {
    actAs(Role::Editor);
    foreach (['send_at', '-send_at'] as $sort) {
        $dates = collect((array) data_get(get("/admin/forge/issues?per_page=50&sort={$sort}")->assertOk()->inertiaProps('records'), 'data.*.send_at'));
        $first = $dates->takeUntil(fn (mixed $date): bool => $date !== null);

        expect($first)->not->toBeEmpty()
            ->and($dates->skip($first->count())->filter(fn (mixed $date): bool => $date === null))->toBeEmpty();
    }
});
