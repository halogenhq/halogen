<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\Relation as EloquentRelation;

/**
 * @template-covariant TRelation of EloquentRelation
 * @template-covariant TValue
 */
final readonly class RelatedColumn
{
    /**
     * @param  class-string<Model>  $model
     * @param  class-string<TRelation>|null  $relationType  Null when the model declares no such relation.
     */
    public function __construct(
        private string $model,
        private string $relation,
        private ?string $relationType,
        private string $name,
    ) {}

    /** @return class-string<Model> */
    public function model(): string
    {
        return $this->model;
    }

    public function relation(): string
    {
        return $this->relation;
    }

    /** @return class-string<TRelation>|null */
    public function relationType(): ?string
    {
        return $this->relationType;
    }

    public function name(): string
    {
        return $this->name;
    }

    /** @internal The model that has the column. */
    public function holder(): Model
    {
        $relation = (new $this->model)->{$this->relation}();
        assert($relation instanceof EloquentRelation);

        return $relation->getRelated();
    }

    /**
     * @internal
     *
     * @return BelongsTo<Model, Model>
     */
    public function belongsTo(): BelongsTo
    {
        $relation = (new $this->model)->{$this->relation}();
        assert($relation instanceof BelongsTo);

        return $relation;
    }
}
