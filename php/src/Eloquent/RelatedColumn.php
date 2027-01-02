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
        /** @internal Whether a search tells its case and its accents apart. */
        public bool $isExact = false,
    ) {}

    /**
     * @internal
     *
     * @return self<TRelation, TValue>
     */
    public function exactly(): self
    {
        return new self($this->model, $this->relation, $this->relationType, $this->name, isExact: true);
    }

    /**
     * @internal The column's value in a language, at the JSON path that Laravel's grammars read.
     *
     * @return self<TRelation, TValue>
     */
    public function inLocale(string $locale): self
    {
        return new self($this->model, $this->relation, $this->relationType, "{$this->name}->{$locale}", $this->isExact);
    }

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

    /** @internal A key as the related model has it, which a request sends as a string. */
    public function key(mixed $key): mixed
    {
        $related = $this->holder();

        return is_numeric($key) && $related->getKeyType() === 'int' && $this->keyName() === $related->getKeyName() ? (int) $key : $key;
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

    /**
     * The model's own column that names the related record, or the relation's name for one that no column of the model does.
     *
     * @internal
     *
     * @return Column<Model, mixed>
     */
    public function foreignKey(): Column
    {
        $relation = $this->loader();

        return new Column($this->model, $relation instanceof BelongsTo ? $relation->getForeignKeyName() : $this->relation);
    }

    /** @internal Whether the model belongs to one record of one kind. */
    public function isBelongsTo(): bool
    {
        return is_a((string) $this->relationType, BelongsTo::class, true) && ! is_a((string) $this->relationType, MorphTo::class, true);
    }

    /** @return EloquentRelation<Model, Model, *> */
    private function loader(): EloquentRelation
    {
        return once(function (): EloquentRelation {
            $relation = (new $this->model)->{$this->relation}();
            assert($relation instanceof EloquentRelation);

            return $relation;
        });
    }
}
