<?php

declare(strict_types=1);

namespace Halogen\Doctor;

use Halogen\Action\BoundAction;
use Halogen\Action\Page;
use Halogen\Cluster;
use Halogen\Form\Hidden;
use Halogen\Http\PageResource;
use Halogen\Http\PanelActionsPage;
use Halogen\Http\ResourceActions;
use Halogen\I18n\Catalogs;
use Halogen\I18n\Words;
use Halogen\Navigation\MenuItem;
use Halogen\Navigation\NavigationItem;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\PanelServices;
use Halogen\Resource;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Lang;

/**
 * The words of the labels that a panel declares and one of its languages leaves in English.
 *
 * @internal
 */
final readonly class UntranslatedWords
{
    public function __construct(private Application $app, private Catalogs $catalogs, private ResourceActions $actions) {}

    /** @return list<array{locale: string, words: non-empty-list<string>}> */
    public function of(PanelDefinition $panel): array
    {
        $locales = array_unique([$panel->languages->locale ?? $this->app->getLocale(), ...array_keys($panel->languages->translations), ...$this->own()]);
        sort($locales);
        $found = [];
        foreach ($locales as $locale) {
            $words = Catalogs::language($locale) === 'en' ? [] : $this->missing($panel, $locale);
            if ($words !== []) {
                $found[] = ['locale' => $locale, 'words' => $words];
            }
        }

        return $found;
    }

    /** @return list<string> The languages of the application's own `lang` files. */
    private function own(): array
    {
        return array_map(fn (string $path): string => basename($path, '.json'), glob($this->app->langPath('*.json')) ?: []);
    }

    /** @return list<string> */
    private function missing(PanelDefinition $panel, string $locale): array
    {
        $before = $this->app->getLocale();
        $served = $this->app->bound(PanelDefinition::class) ? $this->app->make(PanelDefinition::class) : null;
        // Its own messages name the columns.
        $this->app->instance(PanelDefinition::class, $panel);
        PanelServices::forget($this->app);
        $words = [];
        $this->app->setLocale($locale);
        $this->catalogs->onMissing(function (string $text) use (&$words): void {
            $words[$text] = true;
        });
        // What the application itself looks up with `__()`.
        Lang::handleMissingKeysUsing(function (string $key) use (&$words): string {
            if (! str_contains($key, '.')) {
                $words[$key] = true;
            }

            return $key;
        });
        try {
            $this->read($panel);
        } finally {
            Lang::handleMissingKeysUsing(null);
            $this->catalogs->onMissing(null);
            $this->app->setLocale($before);
            $served === null ? $this->app->forgetInstance(PanelDefinition::class) : $this->app->instance(PanelDefinition::class, $served);
            PanelServices::forget($this->app);
        }
        // A column's name is looked up in lowercase too, as Laravel's own messages have it.
        $words = array_filter(array_map(strval(...), array_keys($words)), fn (string $text): bool => mb_ucfirst($text) === $text || ! isset($words[mb_ucfirst($text)]));
        sort($words);

        return $words;
    }

    private function read(PanelDefinition $panel): void
    {
        // Built again, since a filter and a tab take their label as they are made.
        $resources = PanelResources::build($panel, $this->app);
        foreach ($resources as $resource) {
            $this->actionsOf($resource);
            if ($resource instanceof PageResource) {
                if (! $resource->page instanceof PanelActionsPage) {
                    $resource->page->navigationLabel();
                }
            } else {
                $this->labels($resource);
            }
        }
        foreach (array_unique(array_filter(array_map(fn (Resource $resource): ?string => $resource->cluster(), $resources))) as $cluster) {
            Cluster::of($cluster)->navigationLabel();
        }
        foreach ($panel->navigation->groups as $group) {
            $group->label();
        }
        foreach ([...$panel->navigation->items, ...array_merge([], ...$panel->navigation->userMenu)] as $item) {
            $this->item($item);
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function labels(Resource $resource): void
    {
        $resource->navigationLabel();
        $resource->modelLabel();
        $resource->pluralModelLabel();
        foreach ($resource->resolveForm()->fields as $field) {
            if (! $field instanceof Hidden) {
                $field->resolvedLabel();
            }
        }
        $table = $resource->resolveTable();
        foreach ($table->columns as $column) {
            $column->shownLabel();
        }
        foreach ([...$table->filters, ...$table->tabs] as $part) {
            $part->toSchema();
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function actionsOf(Resource $resource): void
    {
        $actions = [$this->actions->ofHeader($resource, Page::Index)];
        if (! $resource instanceof PageResource) {
            array_push($actions, $this->actions->ofRows($resource), $this->actions->ofToolbar($resource), $this->actions->ofHeader($resource, Page::Edit), $this->actions->ofHeader($resource, Page::View));
        }
        foreach ($actions as $placed) {
            array_map(fn (BoundAction $action): string => $action->label(), $placed->all());
        }
    }

    private function item(NavigationItem|MenuItem $item): void
    {
        if ($item->label !== null) {
            Words::text($item->label);
        }
    }
}
