<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Halogen\Action\Input;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\Relation as EloquentRelation;
use ReflectionMethod;
use ReflectionNamedType;

/**
 * @template-covariant TModel of Model|Input
 */
final class Columns
{
    // A property here hides the model's column of the same name, from PHPStan too.
    /** @var class-string<TModel> */
    private readonly string $_model;

    /** @param class-string<TModel> $model */
    public function __construct(string $model)
    {
        $this->_model = $model;
    }

    /**
     * A value that the form takes and no record holds, such as the current password. The resource's `mutateBeforeCreate()`
     * and `mutateBeforeSave()` find it among the validated values, and `onInputs()` takes it once the record is saved.
     *
     * @return Column<TModel, never>
     */
    public function input(string $name): Column
    {
        return new Column($this->_model, $name, isInput: true);
    }

    /** @return Column<TModel, mixed>|Relation<EloquentRelation<Model, Model, mixed>> */
    public function __get(string $name): Column|Relation
    {
        $relation = is_a($this->_model, Model::class, true) ? self::relationType($this->_model, $name) : null;
        if ($relation === null || ! is_a($this->_model, Model::class, true)) {
            return new Column($this->_model, $name);
        }

        return new Relation($this->_model, $name, $relation);
    }

    /**
     * Reads the declared return type, since calling a method that isn't a relation could do anything.
     *
     * @param  class-string<Model>  $model
     * @return class-string<EloquentRelation<Model, Model, mixed>>|null
     */
    private static function relationType(string $model, string $name): ?string
    {
        if (! method_exists($model, $name)) {
            return null;
        }
        $type = (new ReflectionMethod($model, $name))->getReturnType();

        return $type instanceof ReflectionNamedType && is_a($type->getName(), EloquentRelation::class, true) ? $type->getName() : null;
    }
}
