<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Relation;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

/**
 * The places of a model's records under one another. They are read past the user's reach, since a record outside it has its
 * place too, and each row is locked, so that two saves at once can't close a loop between them.
 *
 * @internal
 */
final readonly class Tree
{
    private const int LIMIT = 1000;

    /**
     * @param  class-string<Model>  $model
     * @param  string  $key  The column that a parent is named by.
     * @param  string  $parent  The column that holds it.
     * @param  ?int  $maxDepth  The most levels, counted from 1 for the records without a parent.
     */
    public function __construct(public string $model, public string $key, public string $parent, public ?int $maxDepth = null) {}

    /**
     * Null for a relationship that isn't a BelongsTo of the model to itself.
     *
     * @param  Relation<*>  $parent
     */
    public static function of(Relation $parent, ?int $maxDepth): ?self
    {
        $relation = is_a($parent->relationType(), BelongsTo::class, true) ? (new ($parent->model()))->{$parent->name()}() : null;

        return $relation instanceof BelongsTo && $relation->getRelated()::class === $parent->model()
            ? new self($parent->model(), $relation->getOwnerKeyName(), $relation->getForeignKeyName(), $maxDepth)
            : null;
    }

    /** @return Column<Model, mixed> */
    public function column(): Column
    {
        return new Column($this->model, $this->parent);
    }

    /** Whether the record of the key, or one that isn't created yet, may stand under the other. */
    public function takes(?string $key, string $parent): bool
    {
        if ($key === null && $this->maxDepth === null) {
            return true;
        }
        $above = $this->above($parent);

        return ! in_array($key, $above, true)
            && ($this->maxDepth === null || count($above) + $this->height($key, $this->maxDepth) <= $this->maxDepth);
    }

    /** @return list<string> The key and those that it stands under. */
    private function above(string $key): array
    {
        $above = [];
        while ($key !== '' && ! in_array($key, $above, true) && count($above) < self::LIMIT) {
            $above[] = $key;
            $parent = (new ($this->model))->newQueryWithoutScopes()->where($this->key, $key)->lockForUpdate()->value($this->parent);
            $key = is_scalar($parent) ? (string) $parent : '';
        }

        return $above;
    }

    /** How many levels start at the record, read no further than one past the most. */
    private function height(?string $key, int $most): int
    {
        $height = 1;
        $level = $key === null ? [] : [$key];
        while ($level !== [] && $height <= $most) {
            $level = (new ($this->model))->newQueryWithoutScopes()->whereIn($this->parent, $level)->lockForUpdate()->pluck($this->key)->all();
            $height += $level === [] ? 0 : 1;
        }

        return $height;
    }
}
