<?php

declare(strict_types=1);

namespace Halogen\Stores;

use Illuminate\Database\Eloquent\Model;
use RuntimeException;

/**
 * What `UpdatesRecords::update()` throws where another save changed the record since the user read it. The edit page shows
 * the user what the other save wrote.
 *
 * @template-covariant TRecord of Model
 */
final class StaleSave extends RuntimeException
{
    /** @param TRecord $current The record as the store holds it. */
    public function __construct(public readonly Model $current)
    {
        parent::__construct('The record changed since the user read it.');
    }
}
