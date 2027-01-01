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
        return array_values(array_unique(array_map(fn (Resource $resource): string => $resource->model(), $this->resources())));
    }

    /** @return list<\Halogen\Resource<Model>> The panel's resources of a model, and none of a record store. */
    private function resources(): array
    {
        $resources = [];
        foreach ($this->panel()->resources ?? [] as $class) {
            /** @var \Halogen\Resource<Model> $resource */
            $resource = $this->laravel->make($class);
            if ($resource->recordStore() === null) {
                $resources[] = $resource;
            }
        }

        return $resources;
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
