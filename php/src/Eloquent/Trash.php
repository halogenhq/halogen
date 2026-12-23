<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\MorphTo;
use Illuminate\Database\Eloquent\Relations\Relation;
use Illuminate\Database\Eloquent\SoftDeletingScope;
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

    /**
     * Lets a record name the one that it belongs to while that is in the trash. A relation that is `withoutTrashed()` keeps
     * its own word.
     *
     * @param  Relation<*, *, *>  $relation
     */
    public static function withParent(Relation $relation): void
    {
        if ($relation instanceof BelongsTo && ! $relation instanceof MorphTo) {
            $relation->getQuery()->withoutGlobalScope(SoftDeletingScope::class);
        }
    }

    /**
     * The relation of a query's model as its records name what they belong to.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @return Relation<Model, TModel, *>
     */
    public static function relation(Builder $query, string $name): Relation
    {
        $relation = $query->getRelation($name);
        self::withParent($relation);

        return $relation;
    }

    /** False where a listener of the model stopped it. */
    public static function restore(Model $record): bool
    {
        return method_exists($record, 'restore') && $record->restore() === true;
    }
}
