<?php

declare(strict_types=1);

use App\Admin\CategoryResource;
use App\Admin\PostResource;
use App\Enums\Role;
use App\Enums\Stage;
use App\Models\Category;
use App\Models\Post;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Columns;
use Halogen\Schema\ListLayout;
use Inertia\Testing\AssertableInertia;
use Tests\TestCase;

use function Pest\Laravel\get;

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

it('puts the sections in the order that the editor gives them', function () {
    /** @var TestCase $this */
    actAs(Role::Editor);
    $slugs = Category::query()->where('publication_id', 1)->orderBy('position')->pluck('slug')->all();
    $reversed = array_map(strval(...), array_values(array_reverse(array_filter($slugs, is_string(...)))));

    forge($this)->resource(CategoryResource::class)->reorder($reversed)->assertSaved();

    expect(Category::query()->where('publication_id', 1)->orderBy('position')->pluck('slug')->all())->toBe($reversed);
});

it('opens the comments of a moderator on their own view', function () {
    actAs(Role::Moderator);

    get('/admin/forge/comments')->assertRedirect('/admin/forge/comments?group=&tab=spam');
    get('/admin/forge/comments?group=&tab=spam')->assertInertia(fn (AssertableInertia $page) => $page->where('groups', null)->etc());
});
