<?php

declare(strict_types=1);

namespace Halogen\Records;

use Illuminate\Validation\ValidationException;

/**
 * A call selected no record, or records for an action that runs on others or on none.
 *
 * @internal
 */
final class NothingToRunOn extends ValidationException
{
    public const string EMPTY = 'No record is selected, so nothing ran.';

    public static function because(string $message): self
    {
        return self::withMessages(['selection' => $message]);
    }
}
