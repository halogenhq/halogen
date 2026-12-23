<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Illuminate\Database\Eloquent\Model;
use LogicException;

/**
 * What a model that uses SoftDeletes says of its records.
 *
 * @internal
 */
final class Trash
{
    public static function column(Model $model): string
    {
        $column = method_exists($model, 'getDeletedAtColumn') ? $model->getDeletedAtColumn() : null;

        return is_string($column) ? $column : throw new LogicException($model::class.' keeps no trash: it doesn\'t use SoftDeletes.');
    }

    public static function holds(Model $record): bool
    {
        return $record::isSoftDeletable() && $record->getAttribute(self::column($record)) !== null;
    }

    /** False where a listener of the model stopped it. */
    public static function restore(Model $record): bool
    {
        return method_exists($record, 'restore') && $record->restore() === true;
    }
}
