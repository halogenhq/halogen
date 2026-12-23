<?php

declare(strict_types=1);

namespace Halogen\Stores;

use Illuminate\Database\Eloquent\Model;

/**
 * A store whose records tell one save from the next. Without it, a save compares a hash of the values that the form wrote.
 *
 * @template TRecord of Model
 */
interface VersionsRecords
{
    /**
     * Such as a revision, or the time of the last change.
     *
     * @param  TRecord  $record
     */
    public function version(Model $record): string;
}
