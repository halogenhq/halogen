<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Closure;
use Halogen\PanelDefinition;
use Halogen\Schema\DiscussionAnswerRead;
use Halogen\Schema\DiscussionAnswerStatus;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Connection;
use Illuminate\Database\DatabaseManager;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Query\Builder;
use Illuminate\Support\Carbon;
use Illuminate\Support\Collection;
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

    public const array ANSWER_COLUMNS = ['answers_id', 'answer_status', 'answer_read'];

    private const int CHUNK = 500;

    // In minutes. An answer that takes longer has lost its worker.
    private const int LONGEST_ANSWER = 10;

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
        return $this->insert($context, $author, ['parent_id' => $parent, 'body' => $body, 'mentions' => json_encode($mentions, JSON_THROW_ON_ERROR)]);
    }

    /** @return string The ID of an answer that runs. */
    public function addAnswer(DiscussionContext $context, Authenticatable $asker, string $question, string $thread): string
    {
        return $this->insert($context, $asker, ['parent_id' => $thread, 'body' => '', 'mentions' => '[]', 'answers_id' => $question, 'answer_status' => DiscussionAnswerStatus::Running->value]);
    }

    /** @return bool Whether it still ran, since a stop takes its row. */
    public function completeAnswer(string $id, string $body, DiscussionAnswerRead $read): bool
    {
        return $this->running()->where('id', $id)->update(['body' => $body, 'answer_status' => DiscussionAnswerStatus::Completed->value, 'answer_read' => json_encode($read, JSON_THROW_ON_ERROR | JSON_UNESCAPED_UNICODE)]) > 0;
    }

    /** @return bool Whether it still ran. */
    public function failAnswer(string $id): bool
    {
        return $this->running()->where('id', $id)->update(['answer_status' => DiscussionAnswerStatus::Failed->value]) > 0;
    }

    public function isAnswering(DiscussionContext $context): bool
    {
        return $this->of($context)->where('answer_status', DiscussionAnswerStatus::Running->value)->where('created_at', '>', self::lostBefore())->exists();
    }

    /** Leaves no trace, as nobody replied to an answer that never came. */
    public function forget(string $id): void
    {
        $this->table()->where('id', $id)->delete();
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

    /**
     * What came before an answer, its question left out: the messages of the people, and the answers that completed.
     *
     * @return list<StoredMessage> Newest first.
     */
    public function before(DiscussionUsers $users, DiscussionContext $context, StoredMessage $answer, int $limit): array
    {
        return $this->read($users, $this->finished($context)->whereNull('deleted_at')->where('id', '<', $answer->id)->where('id', '!=', $answer->answers)->orderByDesc('id')->limit($limit));
    }

    /** An answer counts once it came. */
    public function latest(DiscussionContext $context): ?string
    {
        $latest = $this->finished($context)->whereNull('deleted_at')->max('id');

        return is_string($latest) ? $latest : null;
    }

    /** How many of the others' and of the assistant's came after the last that the reader saw. */
    public function unread(DiscussionContext $context, Authenticatable $reader, ?string $seen): int
    {
        $query = $this->finished($context)->whereNull('deleted_at')
            ->where(fn (Builder $query): Builder => $query->whereNull('user_id')->orWhere('user_id', '!=', $reader->getAuthIdentifier())
                ->when($context->reads !== null, fn (Builder $query): Builder => $query->orWhereNotNull('answer_status')));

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

    /**
     * Empties what the user wrote and the answers that they asked for, and takes them out of the mentions of the others.
     *
     * @param  Closure(): Builder  $messages
     */
    public function forgetUser(Closure $messages, int|string $user): int
    {
        $changed = $messages()->where('user_id', $user)->update(['user_id' => null, 'body' => '', 'mentions' => '[]', 'deleted_at' => Date::now()]);
        // A message keeps a key as the browser sent it, a number or its text.
        $number = filter_var($user, FILTER_VALIDATE_INT);
        foreach ($number === false ? [$user] : [$number, (string) $user] as $key) {
            $messages()->whereJsonContains('mentions', $key)->select('id', 'mentions')->chunkById(self::CHUNK, function (Collection $mentioning) use ($user, &$changed): void {
                foreach ($mentioning as $message) {
                    $mentions = is_string($message->mentions) ? json_decode($message->mentions, true) : null;
                    $others = array_values(array_filter(is_array($mentions) ? $mentions : [], fn (mixed $key): bool => is_scalar($key) && (string) $key !== (string) $user));
                    $changed += $this->table()->where('id', $message->id)->update(['mentions' => json_encode($others, JSON_THROW_ON_ERROR)]);
                }
            });
        }

        return $changed;
    }

    /** @param array<string, mixed> $values */
    private function insert(DiscussionContext $context, Authenticatable $user, array $values): string
    {
        $id = (string) Str::ulid();
        $this->table()->insert(['id' => $id, 'panel' => $context->panel, 'context_type' => $context->type, 'context_key' => $context->key, 'user_id' => $user->getAuthIdentifier(), 'created_at' => Date::now(), ...$values]);

        return $id;
    }

    private function running(): Builder
    {
        return $this->table()->where('answer_status', DiscussionAnswerStatus::Running->value);
    }

    /** Those of the people, with the answers that came. A table without the columns of an answer has none. */
    private function finished(DiscussionContext $context): Builder
    {
        return $this->of($context)->when($context->reads !== null, fn (Builder $query): Builder => $query->where(
            fn (Builder $query): Builder => $query->whereNull('answer_status')->orWhere('answer_status', DiscussionAnswerStatus::Completed->value),
        ));
    }

    private static function readOf(?string $stored): ?DiscussionAnswerRead
    {
        $read = $stored === null ? null : json_decode($stored, true);

        return is_array($read) && is_array($read['fields'] ?? null) && is_int($read['messages'] ?? null)
            ? new DiscussionAnswerRead(array_values(array_filter($read['fields'], is_string(...))), $read['messages'])
            : null;
    }

    private static function lostBefore(): Carbon
    {
        return Date::now()->subMinutes(self::LONGEST_ANSWER);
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
            $answer = DiscussionAnswerStatus::tryFrom($text('answer_status') ?? '');
            $isLost = $answer === DiscussionAnswerStatus::Running && $date('created_at') <= self::lostBefore();

            return new StoredMessage(
                (string) $text('id'),
                $text('parent_id'),
                $authors[$text('user_id') ?? ''] ?? null,
                (string) $text('body'),
                array_values(array_filter(is_array($mentions) ? $mentions : [], fn (mixed $key): bool => is_int($key) || is_string($key))),
                $date('created_at') ?? Date::now(),
                $date('edited_at'),
                $text('deleted_at') !== null,
                $isLost ? DiscussionAnswerStatus::Failed : $answer,
                $text('answers_id'),
                self::readOf($text('answer_read')),
            );
        }, array_values($rows));
    }
}
