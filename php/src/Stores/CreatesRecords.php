<?php

declare(strict_types=1);

namespace Halogen\Stores;

use Illuminate\Database\Eloquent\Model;

/**
 * What a store needs for the Create page.
 *
 * @template TRecord of Model
 */
interface CreatesRecords
{
    /**
     * Adds a record that holds the form's valid values, and returns it as the store keeps it.
     *
     * @param  TRecord  $record
     * @return TRecord
     */
    public function create(Model $record): Model;
}
