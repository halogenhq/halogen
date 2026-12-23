<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Post;
use App\Models\Publication;
use App\Models\User;
use Illuminate\Support\Collection;
use Inertia\Testing\AssertableInertia;

use function Pest\Laravel\get;
use function Pest\Laravel\post;

it('ranks the quarter\'s writers for the editors', function () {
    actAs(Role::Editor);
    Post::query()->update(['published_at' => now()->subYear()]);
    [$busy, $other] = [User::query()->where('role', Role::Author)->firstOrFail(), User::query()->where('role', Role::Contributor)->firstOrFail()];
    $forge = Publication::query()->where('slug', 'forge')->firstOrFail();
    $write = fn (User $writer, int $posts) => Post::query()->whereBelongsTo($forge)->where('published', true)->whereYear('published_at', now()->subYear()->year)->limit($posts)->get()
        ->each(fn (Post $post) => $post->forceFill(['user_id' => $writer->id, 'published_at' => now()])->save());
    $write($other, 1);
    $write($busy, 2);

    get('/admin/forge/staff/lenses/top-writers')->assertOk()->assertInertia(fn (AssertableInertia $page) => $page
        ->where('records.data.0.id', $busy->id)->where('records.data.0.posts_this_quarter_count', 2)
        ->where('records.data.1.id', $other->id)->has('records.data', 2));
});

it('keeps old posts on a shelf that creates none', function () {
    actAs(Role::Admin);

    get('/admin/forge/archived-posts')->assertOk()->assertInertia(fn (AssertableInertia $page) => $page
        ->where('canCreate', false)
        ->where('records.data', fn (Collection $posts): bool => $posts->isNotEmpty() && Post::query()->whereKey($posts->pluck('id'))->where('published_at', '>=', now()->subDays(90))->doesntExist()));
    get('/admin/forge/archived-posts/create')->assertForbidden();
    post('/admin/forge/archived-posts', ['title' => 'New'])->assertForbidden();
});
