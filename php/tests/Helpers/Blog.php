<?php

declare(strict_types=1);

use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Newsroom\Tag;
use Illuminate\Support\Facades\Event;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;

/** @param array<string, mixed> $attributes */
function article(array $attributes = []): Post
{
    return Post::query()->forceCreate(['title' => 'Rust in production', 'author_id' => user('writer', uniqid().'@example.com')->id, ...$attributes])->refresh();
}

/** The Forge's tag, as an editor of The Forge alone sees it. */
function tag(string $role = 'editor'): Tag
{
    $forge = publication('forge');
    actingAs($editor = editor($forge));
    $editor->update(['role' => $role]);

    return Tag::query()->create(['publication_id' => $forge->id, 'name' => 'Rust']);
}

/**
 * @param  array<string, mixed>  $query
 * @return array<string, mixed>
 */
function activity(array $query = [], string $panel = 'ledger'): array
{
    return wire(propsOf(get("/{$panel}/activity?".http_build_query($query)), 'ActivityIndexProps'));
}

/** @return list<array{string, array<string, array{mixed, mixed}>}> The event of each entry, with what each field held and holds. */
function loggedChanges(): array
{
    return array_values(ActivityLogEntry::query()->orderBy('id')->get()->map(fn (ActivityLogEntry $entry): array => [
        $entry->event,
        array_column(array_map(fn (array $change): array => [$change['field'], [$change['old'], $change['new']]], $entry->changes), 1, 0),
    ])->all());
}
