<?php

declare(strict_types=1);

namespace Halogen\Console;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Database\Eloquent\Relations\HasManyThrough;
use Illuminate\Database\Eloquent\Relations\MorphMany;
use Illuminate\Database\Eloquent\Relations\Relation;
use ReflectionClass;
use ReflectionMethod;
use ReflectionNamedType;

/**
 * The relations whose records a relation manager lists.
 *
 * @internal
 */
trait NamesRelations
{
    /** @return Relation<Model, Model, *>|null */
    private function manyRelation(Model $owner, ReflectionMethod $method): ?Relation
    {
        // By its declared type, since calling a method that isn't a relation could do anything.
        $type = $method->getReturnType();
        $isMany = $type instanceof ReflectionNamedType && array_any(
            [HasMany::class, MorphMany::class, BelongsToMany::class, HasManyThrough::class],
            fn (string $kind): bool => is_a($type->getName(), $kind, true),
        );
        $relation = $isMany && $method->isPublic() && ! $method->isStatic() && $method->getNumberOfRequiredParameters() === 0 ? $method->invoke($owner) : null;

        return $relation instanceof Relation ? $relation : null;
    }

    /** @return array<string, Relation<Model, Model, *>> Those that the application declares, by name. */
    private function manyRelations(Model $owner): array
    {
        $relations = [];
        foreach ((new ReflectionClass($owner))->getMethods(ReflectionMethod::IS_PUBLIC) as $method) {
            $isOfPackage = str_starts_with((string) $method->getFileName(), $this->laravel->basePath('vendor'));
            $relations[$method->getName()] = $isOfPackage ? null : $this->manyRelation($owner, $method);
        }

        return array_filter($relations);
    }
}
