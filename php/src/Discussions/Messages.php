<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Halogen\PanelDefinition;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Connection;
use Illuminate\Database\DatabaseManager;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Query\Builder;
use Illuminate\Support\Carbon;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Str;

/**
 * The messages of the discussions, newest last by their ULIDs.
 *
 * @internal
 */
final readonly class Messages
{
    public const string TABLE = 'halogen_discussion_messages';

    private const int CHUNK = 500;

    public function __construct(private DatabaseManager $databases) {}

    public function connection(): Connection
    {
        return $this->databases->connection();
    }

    /**
     * @param  list<int|string>  $mentions
     * @return string Its ID.
     */
    public function add(DiscussionContext $context, Authenticatable $author, ?string $parent, string $body, array $mentions): string
    {
        $id = (string) Str::ulid();
        $this->table()->insert([
            'id' => $id,
            'panel' => $context->panel,
            'context_type' => $context->type,
            'context_key' => $context->key,
            'parent_id' => $parent,
            'user_id' => $author->getAuthIdentifier(),
            'body' => $body,
            'mentions' => json_encode($mentions, JSON_THROW_ON_ERROR),
            'created_at' => Date::now(),
        ]);

        return $id;
    }

    /** @param list<int|string> $mentions */
    public function edit(string $id, string $body, array $mentions): void
    {
        $this->table()->where('id', $id)->update(['body' => $body, 'mentions' => json_encode($mentions, JSON_THROW_ON_ERROR), 'edited_at' => Date::now()]);
    }

    /** Its row stays, so that its replies keep their thread. */
    public function delete(string $id): void
    {
        $this->table()->where('id', $id)->update(['deleted_at' => Date::now()]);
    }

    /** @return list<StoredMessage> Newest first. */
    public function page(DiscussionUsers $users, DiscussionContext $context, ?string $before, int $limit): array
    {
        $query = $this->of($context)->orderByDesc('id')->limit($limit);

        return $this->read($users, $before === null ? $query : $query->where('id', '<', $before));
    }

    public function find(DiscussionUsers $users, DiscussionContext $context, string $id, bool $isLocked = false): ?StoredMessage
    {
        return $this->read($users, $this->of($context)->where('id', $id)->lock($isLocked))[0] ?? null;
    }

    public function latest(DiscussionContext $context): ?string
    {
        $latest = $this->of($context)->whereNull('deleted_at')->max('id');

        return is_string($latest) ? $latest : null;
    }

    /** How many of the others' came after the last that the reader saw. */
    public function unread(DiscussionContext $context, Authenticatable $reader, ?string $seen): int
    {
        $query = $this->of($context)->whereNull('deleted_at')
            ->where(fn (Builder $query): Builder => $query->whereNull('user_id')->orWhere('user_id', '!=', $reader->getAuthIdentifier()));

        return ($seen === null ? $query : $query->where('id', '>', $seen))->count();
    }

    /** @return list<int|string> The keys of those who wrote in the thread. */
    public function writersOf(DiscussionContext $context, string $thread): array
    {
        $keys = $this->of($context)->where(fn (Builder $query): Builder => $query->where('id', $thread)->orWhere('parent_id', $thread))->whereNotNull('user_id')->distinct()->pluck('user_id')->all();

        return array_values(array_filter($keys, fn (mixed $key): bool => is_int($key) || is_string($key)));
    }

    /**
     * Forgets the discussions of the records that are gone. Those of a page stay.
     *
     * @param  array<\Halogen\Resource<Model>>  $resources
     */
    public function prune(PanelDefinition $panel, array $resources): int
    {
        $forgotten = 0;
        foreach ($resources as $resource) {
            $of = fn (): Builder => $this->table()->where('panel', $panel->address())->where('context_type', $resource->path());
            foreach (array_chunk($of()->distinct()->pluck('context_key')->all(), self::CHUNK) as $keys) {
                $model = new ($resource->model());
                $kept = $model->newQueryWithoutScopes()->whereKey($keys)->pluck($model->getKeyName())->map(fn (mixed $key): string => is_scalar($key) ? (string) $key : '')->all();
                $gone = array_diff(array_map(fn (mixed $key): string => is_scalar($key) ? (string) $key : '', $keys), $kept);
                $forgotten += $gone === [] ? 0 : $of()->whereIn('context_key', $gone)->delete();
            }
        }

        return $forgotten;
    }

    private function table(): Builder
    {
        return $this->connection()->table(self::TABLE);
    }

    private function of(DiscussionContext $context): Builder
    {
        return $this->table()->where('panel', $context->panel)->where('context_type', $context->type)->where('context_key', $context->key);
    }

    /** @return list<StoredMessage> */
    private function read(DiscussionUsers $users, Builder $query): array
    {
        $rows = array_map(fn (object $row): array => (array) $row, $query->get()->all());
        $keys = array_filter(array_column($rows, 'user_id'), fn (mixed $key): bool => is_int($key) || is_string($key));
        $authors = [];
        foreach ($users->find(array_unique($keys)) as $author) {
            $authors[DiscussionUsers::keyOf($author)] = $author;
        }

        return array_map(function (array $row) use ($authors): StoredMessage {
            $text = fn (string $column): ?string => is_scalar($row[$column] ?? null) ? (string) $row[$column] : null;
            $date = fn (string $column): ?Carbon => $text($column) === null ? null : Date::parse($text($column));
            $mentions = json_decode($text('mentions') ?? '[]', true);

            return new StoredMessage(
                (string) $text('id'),
                $text('parent_id'),
                $authors[$text('user_id') ?? ''] ?? null,
                (string) $text('body'),
                array_values(array_filter(is_array($mentions) ? $mentions : [], fn (mixed $key): bool => is_int($key) || is_string($key))),
                $date('created_at') ?? Date::now(),
                $date('edited_at'),
                $text('deleted_at') !== null,
            );
        }, array_values($rows));
    }
}
