<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Form\Field;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Support\RecordKey;
use Illuminate\Database\Eloquent\Model;

/**
 * What each record held before a run, for its undo.
 *
 * @internal
 */
final class UndoLog
{
    /** @var list<Undo> */
    public private(set) array $undos = [];

    /**
     * Call it in the transaction of the run, once the record is written.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $stored  The record's columns before the run.
     */
    public function add(Resource $resource, Model $record, array $stored): void
    {
        $resource = $resource instanceof ManagedResource ? $resource->related : $resource;
        $passwords = array_map(fn (Field $field): string => $field->name(), array_filter($resource->resolveForm()->fields, fn (Field $field): bool => $field->isWriteOnly()));
        $kept = [$record->getKeyName(), (string) $record->getUpdatedAtColumn(), $resource->resolveVersion()?->name(), ...$record->getHidden(), ...$passwords];
        $previous = array_filter(array_diff_key($stored, array_flip(array_filter($kept))), fn (mixed $value, string $name): bool => array_key_exists($name, $record->getRawOriginal())
            && $record->getRawOriginal($name) !== $value, ARRAY_FILTER_USE_BOTH);
        // The database may write a value in another way than the model holds it.
        $written = $previous === [] ? null : $resource->reachedQuery()->whereKey($record->getKey())->first();
        // One that a cache can't hold, such as a binary column, has no undo.
        if ($written !== null && json_encode($previous) !== false) {
            $version = RecordVersion::of($resource, $written);
            $this->undos[] = new Undo(RecordKey::of($written->getKey()), $previous, $version === null ? null : (string) $version);
        }
    }

    /** Notes that the run put the record in the trash. */
    public function trash(Model $record): void
    {
        $this->undos[] = new Undo(RecordKey::of($record->getKey()));
    }

    /**
     * Forgets the records that a failure rolled back.
     */
    public function clear(): void
    {
        $this->undos = [];
    }
}
