<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\SavedViews\SavedView;
use Halogen\Schema\Map;
use Halogen\Schema\SavedView as Schema;
use Halogen\Schema\SavedViews;
use Halogen\Schema\TableDensity;
use Halogen\Schema\TableLayout;
use Halogen\Schema\TableState;
use Halogen\Table\Column;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;
use Illuminate\Support\Facades\Auth;

/**
 * The views that a user keeps of a list. What each applies goes through the table as the user sees it, when it's saved and
 * whenever it's read, since the table and who sees its columns change.
 *
 * @internal
 */
final readonly class ListViews
{
    public const int MAX_QUERY = 8000;

    private const int MIN_WIDTH = 48;

    private const int MAX_WIDTH = 960;

    public function __construct(private PanelDefinition $panel, private CurrentTenant $tenant, private ResourceAccess $access) {}

    /** @return list<string> What the database lacks of them. */
    public static function migrated(PanelDefinition $panel): array
    {
        $view = new SavedView;

        return ! $panel->savesViews || $view->getConnection()->getSchemaBuilder()->hasTable($view->getTable()) ? [] : [
            "The database has no table [{$view->getTable()}]: run `php artisan vendor:publish --tag=halogen-saved-views-migrations`, then `php artisan migrate`.",
        ];
    }

    public function isKept(ListTable $table): bool
    {
        return $this->panel->savesViews && $table->declared->hasSavedViews;
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function shown(Resource $resource, ListTable $table): SavedViews
    {
        return new SavedViews($this->access->allows($resource, 'shareViews'), array_values($this->read($this->of($resource))->map(fn (SavedView $view): Schema => new Schema(
            $view->id,
            $view->is_default && $this->isOwn($view),
            $this->isOwn($view),
            $view->name,
            $view->shared,
            $this->stateOf($view, $table),
        ))->all()));
    }

    /** @return Collection<int, SavedView> The user's own of every list, then those that others share. */
    public function everyList(): Collection
    {
        return $this->read(SavedView::query()->where('panel', $this->scope()));
    }

    /**
     * @param  Builder<SavedView>  $views
     * @return Collection<int, SavedView>
     */
    private function read(Builder $views): Collection
    {
        [$own, $others] = $views->where(fn (Builder $views): Builder => $views->where('user_id', $this->user())->orWhere('shared', true))
            ->orderBy('name')->orderBy('id')->get()->partition($this->isOwn(...));

        return $own->concat($others);
    }

    public function stateOf(SavedView $view, ListTable $table): TableState
    {
        return $this->state($table, $view->state['query'] ?? null, self::layout($view->state['layout'] ?? null));
    }

    /**
     * The query of the view that the list opens on.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function opening(Resource $resource, ListTable $table): ?string
    {
        $view = $this->own($resource)->where('is_default', true)->first();
        $query = $view === null ? '' : $this->state($table, $view->state['query'] ?? null, null)->query;

        return $query === '' ? null : $query;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $values
     */
    public function create(Resource $resource, array $values): void
    {
        $this->write($resource, new SavedView(['user_id' => $this->user(), 'panel' => $this->scope(), 'resource' => PanelResources::listPath($resource)]), $values);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $values
     */
    public function update(Resource $resource, string $id, array $values): void
    {
        $this->write($resource, $this->own($resource)->findOrFail($id), $values);
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function delete(Resource $resource, string $id): void
    {
        $this->own($resource)->findOrFail($id)->delete();
    }

    public function state(ListTable $table, mixed $query, ?TableLayout $layout): TableState
    {
        return new TableState($layout === null ? null : $this->known($table, $layout), is_string($query) ? ListQuery::kept($table, $query) : '');
    }

    /** The layout, or null for what isn't one. */
    public static function layout(mixed $sent): ?TableLayout
    {
        if (! is_array($sent) || array_diff(['columnOrder', 'columnSizing', 'columnVisibility', 'density', 'pinned'], array_keys($sent)) !== [] || count($sent) !== 5) {
            return null;
        }
        [$order, $sizing, $visibility, $pinned] = [$sent['columnOrder'], $sent['columnSizing'], $sent['columnVisibility'], $sent['pinned']];
        $density = is_string($sent['density']) ? TableDensity::tryFrom($sent['density']) : null;
        if ($density === null || ! is_array($order) || ! is_array($pinned) || ! is_array($sizing) || ! is_array($visibility) || ! array_is_list($order) || ! array_is_list($pinned)) {
            return null;
        }
        $names = array_values(array_filter($order, is_string(...)));
        $first = array_values(array_filter($pinned, is_string(...)));
        $widths = array_filter($sizing, fn (mixed $width): bool => is_int($width) && $width >= 0);
        $shown = array_filter($visibility, is_bool(...));

        return [count($names), count($first), count($widths), count($shown)] === [count($order), count($pinned), count($sizing), count($visibility)]
            ? new TableLayout($names, new Map($widths), new Map($shown), $density, $first)
            : null;
    }

    private function known(ListTable $table, TableLayout $layout): TableLayout
    {
        $names = array_map(fn (Column $column): string => $column->name(), $table->columns);
        $toggled = array_map(fn (Column $column): string => $column->name(), array_filter($table->columns, fn (Column $column): bool => $column->isToggleable));

        return new TableLayout(
            array_values(array_unique(array_intersect($layout->columnOrder, $names))),
            new Map(array_map(fn (int $width): int => min(max($width, self::MIN_WIDTH), self::MAX_WIDTH), array_intersect_key($layout->columnSizing->entries, array_flip($names)))),
            new Map(array_intersect_key($layout->columnVisibility->entries, array_flip($toggled))),
            $layout->density,
            array_values(array_unique(array_intersect($layout->pinned, $names))),
        );
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $values
     */
    private function write(Resource $resource, SavedView $view, array $values): void
    {
        $view->getConnection()->transaction(function () use ($resource, $view, $values): void {
            if (($values['is_default'] ?? false) === true) {
                $this->own($resource)->where('is_default', true)->update(['is_default' => false]);
            }
            $view->fill($values)->save();
        });
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return Builder<SavedView>
     */
    private function of(Resource $resource): Builder
    {
        return SavedView::query()->where('panel', $this->scope())->where('resource', PanelResources::listPath($resource));
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return Builder<SavedView>
     */
    private function own(Resource $resource): Builder
    {
        return $this->of($resource)->where('user_id', $this->user());
    }

    public function isOwn(SavedView $view): bool
    {
        return (string) $view->user_id === $this->user();
    }

    private function user(): string
    {
        $id = Auth::id();

        return $id === null ? abort(401) : (string) $id;
    }

    private function scope(): string
    {
        return $this->tenant->placeIn($this->panel->id);
    }
}
