<?php

declare(strict_types=1);

use App\Enums\Role;
use Illuminate\Support\Facades\DB;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\getJson;

/** @return array<string, mixed> The first result that the role finds, by resource. */
function paletteOf(Role $role, string $search, string $title = 'forge'): array
{
    actingAs(persona($role));
    /** @var list<array{resource: string, results: list<mixed>}> $groups */
    $groups = getJson("/admin/{$title}/global-search?".http_build_query(['search' => $search]))->assertOk()->json();

    return array_map(fn (array $results): mixed => $results[0], array_column($groups, 'results', 'resource'));
}

it('finds each title\'s own posts', function () {
    expect(paletteOf(Role::Admin, 'ESP32-C6'))->not->toHaveKey('posts')->and(paletteOf(Role::Admin, 'ESP32-C6', 'anvil'))->toHaveKey('posts');
});

it('shows an editor whose post it is, in their language', function () {
    $post = paletteOf(Role::Editor, 'Laravel practice')['posts'];

    expect(data_get($post, 'url'))->toBe('http://localhost/admin/forge/posts/2/edit')
        ->and(data_get($post, 'details.*.label'))->toBe(['Tác giả', 'Chuyên mục'])->and(data_get($post, 'details.0.value'))->toBe('Bao Le')
        ->and(data_get(paletteOf(Role::Contributor, 'Laravel practice'), 'posts.url'))->toBe('http://localhost/admin/forge/posts/2/edit')
        ->and(paletteOf(Role::Author, 'Laravel practice'))->not->toHaveKey('posts');
});

it('keeps readers\' addresses with the community team', function () {
    expect(paletteOf(Role::Moderator, 'anh.nguyen@example.net'))->toHaveKey('subscribers')
        ->and(paletteOf(Role::Viewer, 'anh.nguyen@example.net'))->toBe([])
        ->and(paletteOf(Role::Admin, 'Hanoi'))->toHaveKey('venues')
        ->and(data_get(paletteOf(Role::Admin, 'Rust in production'), 'meetups.details.0.value'))->toBe('The Forge Loft');
});

it('searches a list in trigram mode through its indexes', function () {
    DB::enableQueryLog();
    expect(paletteOf(Role::Moderator, 'anh.nguyen@example.net'))->toHaveKey('subscribers');
    $searches = array_filter(array_column(DB::getQueryLog(), 'query'), fn (string $sql): bool => str_contains($sql, 'from "subscribers"') && str_contains($sql, 'ilike'));

    expect($searches)->toHaveCount(1)
        ->and($searches)->each->toContain('immutable_unaccent("subscribers"."email") ilike');
})->skip(fn (): bool => DB::getDriverName() !== 'pgsql', 'Only PostgreSQL has a trigram index.');
