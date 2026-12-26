<?php

declare(strict_types=1);

namespace Halogen\Collaboration;

use Halogen\Collaboration\Yjs\InvalidUpdate;
use Halogen\Collaboration\Yjs\Nesting;
use Halogen\Collaboration\Yjs\Update;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Database\Connection;
use Illuminate\Database\DatabaseManager;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Str;
use RuntimeException;

/**
 * The drafts of collaborative documents. A draft is the state of a Yjs document, which a save of the record never reads.
 *
 * @internal
 */
#[Scoped]
final readonly class Drafts
{
    public const string TABLE = 'halogen_collaboration_drafts';

    // An update is merged again when another one changed the draft meanwhile.
    private const int ATTEMPTS = 5;

    public function __construct(private DatabaseManager $databases) {}

    /** @throws InvalidUpdate */
    public function find(Document $document): ?Draft
    {
        $row = $this->connection()->table(self::TABLE)->where($document->columns())->first(['state', 'version']);
        if ($row === null) {
            return null;
        }
        [$state, $version] = [$row->state ?? null, $row->version ?? null];
        $draft = new Draft(Update::decode(is_string($state) ? (string) base64_decode($state, true) : ''), is_numeric($version) ? (int) $version : 0);

        return Nesting::isBounded($draft->state) ? $draft : throw new InvalidUpdate;
    }

    /** @return bool False where another browser started the draft first. */
    public function create(Document $document, Update $state): bool
    {
        return $this->connection()->table(self::TABLE)->insertOrIgnore([
            'id' => (string) Str::ulid(),
            ...$document->columns(),
            'state' => base64_encode($state->encode()),
            'version' => 1,
            'created_at' => Date::now(),
            'updated_at' => Date::now(),
        ]) === 1;
    }

    /**
     * Merges into the draft what the closure makes of it.
     *
     * @param  callable(Update): ?Update  $change
     * @return Update|null What it merged, or null without a draft or a change.
     *
     * @throws InvalidUpdate
     */
    public function change(Document $document, callable $change): ?Update
    {
        for ($attempt = 0; $attempt < self::ATTEMPTS; $attempt++) {
            $draft = $this->find($document);
            $update = $draft === null ? null : $change($draft->state);
            if ($draft === null || $update === null) {
                return null;
            }
            $merged = $draft->state->merge($update);
            if (! Nesting::isBounded($merged)) {
                throw new InvalidUpdate;
            }
            if ($this->replace($document, $draft->version, $merged)) {
                return $update;
            }
        }

        throw new RuntimeException("The draft of [{$document->field}] of the record [{$document->key}] changed under ".self::ATTEMPTS.' merges in a row.');
    }

    /** @return int How many no edit changed in that many days. */
    public function prune(string $panel, int $days): int
    {
        return $this->connection()->table(self::TABLE)->where('panel', $panel)->where('updated_at', '<', Date::now()->subDays($days))->delete();
    }

    private function replace(Document $document, int $version, Update $state): bool
    {
        return $this->connection()->table(self::TABLE)->where($document->columns())->where('version', $version)
            ->update(['state' => base64_encode($state->encode()), 'version' => $version + 1, 'updated_at' => Date::now()]) === 1;
    }

    private function connection(): Connection
    {
        return $this->databases->connection();
    }
}
