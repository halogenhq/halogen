<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\MorphTo;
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

    /** @internal Whether the record belongs to the related one, which it names in the trash too. */
    public function isOfParent(): bool
    {
        return is_a((string) $this->relationType, BelongsTo::class, true) && ! is_a((string) $this->relationType, MorphTo::class, true);
    }

    /** @internal The model that has the column. */
    public function holder(): Model
    {
        return $this->loader()->getRelated();
    }

    /** @internal The related model's column that a foreign key or a join table holds. */
    public function keyName(): string
    {
        $relation = $this->loader();

        return match (true) {
            $relation instanceof BelongsTo => $relation->getOwnerKeyName(),
            $relation instanceof BelongsToMany => $relation->getRelatedKeyName(),
            default => $relation->getRelated()->getKeyName(),
        };
    }

    /**
     * @internal
     *
     * @return BelongsTo<Model, Model>
     */
    public function belongsTo(): BelongsTo
    {
        $relation = $this->loader();
        assert($relation instanceof BelongsTo);

        return $relation;
    }

    /** @return EloquentRelation<*, *, *> */
    private function loader(): EloquentRelation
    {
        $relation = (new $this->model)->{$this->relation}();
        assert($relation instanceof EloquentRelation);

        return $relation;
    }
}
