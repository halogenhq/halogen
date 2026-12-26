<?php

declare(strict_types=1);

namespace Halogen\Console;

use Illuminate\Database\Eloquent\Model;

/** @internal */
trait NamesModel
{
    private function modelOf(string $name): ?Model
    {
        $class = str_replace('/', '\\', $name);
        $class = class_exists($class) ? ltrim($class, '\\') : $this->qualifyModel($class);
        if (! is_a($class, Model::class, true)) {
            $this->components->error("[{$class}] is no Eloquent model.");

            return null;
        }

        return new $class;
    }

    /**
     * What the written class calls the model, and its `use` lines.
     *
     * @param  string  $class  The written class, whose own name is taken too.
     * @param  list<class-string>  $imports
     * @return array{string, string}
     */
    private function importing(string $class, Model $model, array $imports): array
    {
        // A model called `Form`, for one, keeps its full name beside the builder.
        $isTaken = in_array(strtolower(class_basename($model)), array_map(fn (string $import): string => strtolower(class_basename($import)), [$class, ...$imports]), true);
        $uses = array_map(fn (string $import): string => "use {$import};", $isTaken ? $imports : [$model::class, ...$imports]);

        return [$isTaken ? '\\'.$model::class : class_basename($model), implode("\n", $uses)];
    }
}
