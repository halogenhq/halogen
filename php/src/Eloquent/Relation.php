<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\Relation as EloquentRelation;

/**
 * @template-covariant TRelation of EloquentRelation
 */
final class Relation
{
    // A property here hides the related model's column of the same name, from PHPStan too.
    /** @var array{class-string<Model>, string, class-string<TRelation>} */
    private readonly array $_relation;

    /**
     * @param  class-string<Model>  $model
     * @param  class-string<TRelation>  $type
     */
    public function __construct(string $model, string $name, string $type)
    {
        $this->_relation = [$model, $name, $type];
    }

    public function name(): string
    {
        return $this->_relation[1];
    }

    /**
     * @internal
     *
     * @return class-string<Model>
     */
    public function model(): string
    {
        return $this->_relation[0];
    }

    /**
     * @internal
     *
     * @return class-string<TRelation>
     */
    public function relationType(): string
    {
        return $this->_relation[2];
    }

    /** @return RelatedColumn<TRelation, mixed> */
    public function __get(string $name): RelatedColumn
    {
        [$model, $relation, $type] = $this->_relation;

        return new RelatedColumn($model, $relation, $type, $name);
    }
}
