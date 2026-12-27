<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\PanelDefinition;
use Halogen\Panels;
use Halogen\Resource;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

/** @internal */
trait NamesPanel
{
    private function panelId(): string
    {
        return $this->textOption('panel') ?? 'admin';
    }

    private function panel(): ?PanelDefinition
    {
        return array_find($this->laravel->make(Panels::class)->all(), fn (PanelDefinition $panel): bool => $panel->id === $this->panelId());
    }

    /** Whether the panel finds the class of the file by itself. */
    private function isDiscovered(string $path): bool
    {
        return array_any($this->panel()->discovers ?? [], fn (string $directory): bool => str_starts_with($path, rtrim($directory, '/\\').DIRECTORY_SEPARATOR));
    }

    /** @return list<class-string<Model>> The models whose records the panel's resources list. */
    private function listed(): array
    {
        $models = [];
        foreach ($this->panel()->resources ?? [] as $class) {
            /** @var resource<Model> $resource */
            $resource = $this->laravel->make($class);
            if ($resource->recordStore() === null) {
                $models[] = $resource->model();
            }
        }

        return array_values(array_unique($models));
    }

    /** Whether the panel has a resource of the model, whose query and policy a field, a filter and a relation manager of it follow. */
    private function hasResourceOf(Model $model): bool
    {
        if (in_array($model::class, $this->listed(), true)) {
            return true;
        }
        // The panel was read before this command wrote it.
        $class = $this->resourceClass($model);

        return $this->isDiscovered($this->getPath($class)) && is_a($class, Resource::class, true) && $this->laravel->make($class)->model() === $model::class;
    }

    private function resourceClass(Model $model): string
    {
        return $this->inPanel(rtrim($this->rootNamespace(), '\\'), class_basename($model).'Resource');
    }

    /** What gives the panel a resource of the model. */
    private function listing(Model $model): string
    {
        $class = $this->resourceClass($model);

        return class_exists($class) ? "Add [{$class}::class] to the panel's resources()" : 'Run ['.MissingResource::command($model::class, $this->panelId()).']';
    }

    /** Says what the resource or the relation manager of the body leaves out, and what gives it the rest. */
    private function report(ResourceBody $body): void
    {
        array_map($this->components->warn(...), $body->skipped);
        foreach ($body->unlisted as $key => [$related, $at]) {
            $this->components->warn('The panel has no resource of ['.$related::class."], so the form takes [{$key}] as it is typed. {$this->listing($related)}, then write [Select::relationship({$at})] in its place and [SelectFilter::relationship({$at})] among the filters.");
        }
    }

    /** @return class-string<Model>|null The model of the panel's users. */
    private function user(): ?string
    {
        $guard = $this->panel()->guard ?? config('auth.defaults.guard');
        $provider = is_string($guard) ? config("auth.guards.{$guard}.provider") : null;
        $model = is_string($provider) ? config("auth.providers.{$provider}.model") : null;

        return is_string($model) && is_a($model, Model::class, true) ? $model : null;
    }

    /** The ability of the panel itself, which a page and its action start from. */
    private function panelAbility(): string
    {
        return $this->panel()->access ?? "open-{$this->panelId()}";
    }

    private function inPanel(string $rootNamespace, string $directory): string
    {
        return $rootNamespace.'\\'.Str::studly($this->panelId())."\\{$directory}";
    }
}
