<?php

declare(strict_types=1);

namespace Halogen\Stores;

use Illuminate\Database\Eloquent\Model;

/**
 * What a store needs for the edit page.
 *
 * @template TRecord of Model
 */
interface UpdatesRecords
{
    /**
     * Writes the record, which holds the form's valid values, over the one of the key, and returns it as the store keeps it.
     * `isDirty()` and `getOriginal()` tell what the form changed.
     *
     * @param  TRecord  $record
     * @param  string|null  $version  What `VersionsRecords` said of the record that the user edited, or null for a store without versions. Compare it in the same step as the write.
     * @return TRecord
     *
     * @throws StaleSave<TRecord> Where the record has another version by now. Write nothing then.
     */
    public function update(string $key, Model $record, ?string $version): Model;
}
