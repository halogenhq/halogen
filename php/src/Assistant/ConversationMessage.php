<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Halogen\Schema\ConversationPart;
use Illuminate\Database\Eloquent\Attributes\Guarded;
use Illuminate\Database\Eloquent\Concerns\HasUlids;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Carbon;

/**
 * A message of the user's, or an answer, whose row its run writes as it goes.
 *
 * @property string $id
 * @property string $conversation_id
 * @property int $position
 * @property string $role
 * @property AnswerStatus $status
 * @property string $parts What the browser shows, in JSON.
 * @property array<string, mixed> $steps
 * @property int $input_tokens
 * @property int $output_tokens
 * @property Carbon $created_at
 * @property Carbon $updated_at
 */
#[Guarded([])]
final class ConversationMessage extends Model
{
    use HasUlids;

    public const string USER = 'user';

    public const string ASSISTANT = 'assistant';

    protected $table = 'halogen_conversation_messages';

    /** @return list<ConversationPart> */
    public function shownParts(): array
    {
        return StoredParts::read($this->parts);
    }

    /**
     * Writes the row where it still has the status, which a stop from any server changes.
     *
     * @param  array<string, mixed>  $values
     */
    public function writeWhile(AnswerStatus $status, array $values): bool
    {
        $changed = (clone $this)->forceFill($values);
        $row = self::query()->whereKey($this->id)->where('status', $status)->toBase();
        $changed->setUpdatedAt($values['updated_at'] ?? $this->freshTimestamp());
        // MySQL counts a row that holds the same values already as none.
        $dirty = $changed->getDirty();
        $written = $dirty !== [] && (clone $row)->update($dirty) === 1 || ! isset($values['status']) && $row->exists();
        if ($written) {
            $this->setRawAttributes($changed->getAttributes(), sync: true);
        }

        return $written;
    }

    /**
     * As `writeWhile()`, where the row holds the steps that this one read too: another request may have answered them, and
     * the row may have come to the same status again.
     *
     * @param  array<string, mixed>  $values
     */
    public function writeAsRead(AnswerStatus $status, array $values): bool
    {
        return $this->getConnection()->transaction(function () use ($status, $values): bool {
            $row = self::query()->whereKey($this->id)->lockForUpdate()->first(['id', 'steps']);

            // Each write of the steps encrypts them anew.
            return $row !== null && $row->getRawOriginal('steps') === $this->getRawOriginal('steps') && $this->writeWhile($status, $values);
        });
    }

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['status' => AnswerStatus::class, 'parts' => 'encrypted', 'steps' => 'encrypted:array', 'position' => 'integer', 'input_tokens' => 'integer', 'output_tokens' => 'integer'];
    }
}
