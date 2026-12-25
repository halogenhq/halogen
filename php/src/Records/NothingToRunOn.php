<?php

declare(strict_types=1);

namespace Halogen\Records;

use Halogen\Action\ActionKind;
use Halogen\Http\Catalog;
use Illuminate\Validation\ValidationException;

/**
 * A call selected no record, or records for an action that runs on others or on none.
 *
 * @internal
 */
final class NothingToRunOn extends ValidationException
{
    /** Whether the call selected records, and there are none. */
    public private(set) bool $isEmpty = false;

    public private(set) ?ActionKind $kind = null;

    /** @param ActionKind|null $kind Null for a relationship's action. */
    public static function nothingSelected(?ActionKind $kind): self
    {
        $nothing = self::withMessages([self::part($kind) => Catalog::current()->message('ai.errors.empty')]);
        [$nothing->isEmpty, $nothing->kind] = [true, $kind];

        return $nothing;
    }

    public static function misdirected(ActionKind $kind): self
    {
        $nothing = self::withMessages([self::part($kind) => match ($kind) {
            ActionKind::Bulk => 'This action runs on a selection of records: send their `keys`, or `all`.',
            ActionKind::Record => 'This action runs on one record: name its key alone.',
            default => 'This action runs on no record: name none.',
        }]);
        $nothing->kind = $kind;

        return $nothing;
    }

    private static function part(?ActionKind $kind): string
    {
        return $kind === ActionKind::Record ? 'selection.keys' : 'selection';
    }
}
