<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Resource;
use Illuminate\Database\Eloquent\Model;

/** @internal */
trait NamesResources
{
    use NamesPanel;

    /** @var list<class-string<Model>> The models that get a resource beside this one. */
    private array $adding = [];

    /** Whether the panel has a resource of the model, whose query and policy a field, a filter and a relation manager of it follow. */
    private function hasResourceOf(Model $model): bool
    {
        if (in_array($model::class, [...$this->adding, ...$this->listed()], true)) {
            return true;
        }

        return $this->writtenResourceOf($model) !== null;
    }

    /** @return \Halogen\Resource<Model>|null The resource that a command wrote after the panel was read. */
    private function writtenResourceOf(Model $model): ?Resource
    {
        $class = $this->resourceClass($model);
        $path = $this->getPath($class);
        if (! $this->files->exists($path) || ! $this->isDiscovered($path) || ! is_a($class, Resource::class, true)) {
            return null;
        }
        /** @var \Halogen\Resource<Model> $resource */
        $resource = $this->laravel->make($class);

        return $resource->model() === $model::class ? $resource : null;
    }

    /** @return list<\Halogen\Resource<Model>> The panel's resources of the model. */
    private function resourcesOf(Model $model): array
    {
        $resources = array_filter($this->resources(), fn (Resource $resource): bool => $resource->model() === $model::class);

        return $resources === [] ? array_filter([$this->writtenResourceOf($model)]) : array_values($resources);
    }

    private function resourceClass(Model $model): string
    {
        return $this->inPanel(rtrim($this->rootNamespace(), '\\'), class_basename($model).'Resource');
    }

    /** What gives the panel a resource of the model. */
    private function listing(Model $model): string
    {
        $class = $this->resourceClass($model);

        return $this->files->exists($this->getPath($class)) ? "Add [{$class}::class] to the panel's resources()" : 'Run ['.MissingResource::command($model::class, $this->panelId()).']';
    }

    /** Says what the resource or the relation manager of the body leaves out, and what gives it the rest. */
    private function report(ResourceBody $body): void
    {
        array_map($this->components->warn(...), $body->skipped);
        foreach ($body->unlisted as $key => [$related, $at]) {
            $this->components->warn('The panel has no resource of ['.$related::class."], so the form takes [{$key}] as it is typed. {$this->listing($related)}, then write [Select::relationship({$at})] in its place and [SelectFilter::relationship({$at})] among the filters.");
        }
    }
}
