<?php

declare(strict_types=1);

namespace Halogen\PHPStan;

use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Illuminate\Database\Eloquent\Relations\Relation as EloquentRelation;
use PHPStan\Analyser\OutOfClassScope;
use PHPStan\Reflection\ClassReflection;
use PHPStan\Reflection\PropertiesClassReflectionExtension;
use PHPStan\Reflection\PropertyReflection;
use PHPStan\Type\Generic\GenericObjectType;
use PHPStan\Type\ObjectType;
use PHPStan\Type\Type;
use PHPStan\Type\TypeCombinator;

final class ColumnsExtension implements PropertiesClassReflectionExtension
{
    public function hasProperty(ClassReflection $classReflection, string $propertyName): bool
    {
        return $this->typeOf($classReflection, $propertyName) !== null;
    }

    public function getProperty(ClassReflection $classReflection, string $propertyName): PropertyReflection
    {
        return new ColumnProperty($classReflection, $this->typeOf($classReflection, $propertyName) ?? throw new \LogicException($propertyName));
    }

    private function typeOf(ClassReflection $class, string $name): ?Type
    {
        $templates = $class->getActiveTemplateTypeMap();

        if ($class->is(Columns::class)) {
            $model = $templates->getType('TModel');
            if ($model === null) {
                return null;
            }
            $relation = $this->relationOf($model, $name);
            if ($relation !== null) {
                return new GenericObjectType(Relation::class, [$relation]);
            }
            $value = $this->columnOf($model, $name);

            return $value === null ? null : new GenericObjectType(Column::class, [$model, $value]);
        }

        if ($class->is(Relation::class)) {
            $relation = $templates->getType('TRelation');
            if ($relation === null) {
                return null;
            }
            $value = $this->columnOf($relation->getTemplateType(EloquentRelation::class, 'TRelatedModel'), $name);

            return $value === null ? null : new GenericObjectType(RelatedColumn::class, [$relation, $value]);
        }

        return null;
    }

    private function relationOf(Type $model, string $name): ?Type
    {
        if (! $model->hasMethod($name)->yes()) {
            return null;
        }
        $type = $model->getMethod($name, new OutOfClassScope)->getVariants()[0]->getReturnType();

        return (new ObjectType(EloquentRelation::class))->isSuperTypeOf($type)->yes() ? $type : null;
    }

    // Larastan gives a model's columns as properties, and an @property tag does. A property that PHP declares, such as
    // `$exists`, is no column, and neither is one that can't be written, such as `$comments_count`. One that only the model
    // reads, such as `$connection`, hides no column from a query, so its tag names it.
    private function columnOf(Type $model, string $name): ?Type
    {
        if ((new ObjectType(Input::class))->isSuperTypeOf($model)->yes()) {
            return $model->hasInstanceProperty($name)->yes()
                ? TypeCombinator::removeNull($model->getInstanceProperty($name, new OutOfClassScope)->getReadableType())
                : null;
        }
        foreach ($model->getObjectClassReflections() as $class) {
            if ($class->hasNativeProperty($name)) {
                $tag = $class->getNativeProperty($name)->isPublic() ? null : $class->getPropertyTags()[$name] ?? null;

                return $tag?->getWritableType() === null ? null : TypeCombinator::removeNull($tag->getReadableType() ?? $tag->getWritableType());
            }
        }
        if (! $model->hasInstanceProperty($name)->yes()) {
            return null;
        }
        $property = $model->getInstanceProperty($name, new OutOfClassScope);

        // Below level 7 PHPStan passes two types that share a null, so a nullable date would pass for a boolean.
        return $property->isWritable() ? TypeCombinator::removeNull($property->getReadableType()) : null;
    }
}
