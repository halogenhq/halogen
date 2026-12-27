<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Dashboard;
use Halogen\DashboardLayouts\Arrangement;
use Halogen\DashboardLayouts\DashboardLayout;
use Halogen\DashboardLayouts\PlacedWidget;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Schema\Absent;
use Halogen\Schema\DashboardLayout as Schema;
use Halogen\Schema\Widget;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Widgets\Placement;
use Halogen\Widgets\WidgetProps;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Support\Facades\Auth;

/**
 * The layouts that a user keeps of the panel's dashboards.
 *
 * @internal
 */
final readonly class DashboardLayouts
{
    public function __construct(private PanelDefinition $panel, private CurrentTenant $tenant, private PanelResources $resources, private WidgetProps $widgets) {}

    public static function has(PanelDefinition $panel, Dashboard $dashboard): bool
    {
        return $panel->keepsDashboardLayouts && $dashboard->hasLayouts();
    }

    /** @return list<string> What the database lacks of it. */
    public static function migrated(PanelDefinition $panel): array
    {
        $layout = new DashboardLayout;

        return ! $panel->keepsDashboardLayouts || $layout->getConnection()->getSchemaBuilder()->hasTable($layout->getTable()) ? [] : [
            "The database has no table [{$layout->getTable()}]: run `php artisan vendor:publish --tag=halogen-dashboard-layouts-migrations`, then `php artisan migrate`.",
        ];
    }

    /** @return list<PlacedWidget>|null What the user stored, or null for none. */
    public function stored(PageResource $dashboard): ?array
    {
        $layout = $this->own($dashboard)->first();

        return $layout === null ? null : array_values(array_filter(array_map(PlacedWidget::read(...), $layout->widgets)));
    }

    /**
     * @param  list<PlacedWidget>|null  $stored
     * @param  list<Widget>  $widgets  Those that the user may see, as declared.
     * @return array{list<Widget>, Schema} The ones to show, and what else the page may do with them.
     */
    public function arrange(PageResource $dashboard, ?array $stored, array $widgets): array
    {
        $open = array_column($widgets, null, 'name');
        $shown = [];
        foreach (Arrangement::of(self::declared($dashboard), $stored ?? []) as $placed) {
            if (! $placed->isHidden && isset($open[$placed->name])) {
                $shown[] = $open[$placed->name];
            }
        }

        return [$shown, new Schema(
            hidden: array_values(array_filter($widgets, fn (Widget $widget): bool => ! in_array($widget, $shown, true))),
            url: $this->resources->url($dashboard, 'layout.update'),
            isCustomized: $stored !== null ?: Absent::Property,
        )];
    }

    /** @param list<PlacedWidget> $sent */
    public function write(PageResource $dashboard, array $sent): void
    {
        $denied = array_values(array_map(
            fn (Placement $placed): string => $placed->widget()->name(),
            array_filter($dashboard->widgets(), fn (Placement $placed): bool => ! $this->widgets->isOpen($placed)),
        ));
        $widgets = Arrangement::kept(self::declared($dashboard), $denied, $this->stored($dashboard) ?? [], $sent);
        DashboardLayout::query()->upsert(
            [[...$this->key($dashboard), 'widgets' => json_encode($widgets, JSON_THROW_ON_ERROR)]],
            ['user_id', 'panel', 'dashboard'],
            ['widgets'],
        );
    }

    public function delete(PageResource $dashboard): void
    {
        $this->own($dashboard)->delete();
    }

    /** @return list<PlacedWidget> */
    private static function declared(PageResource $dashboard): array
    {
        return array_map(fn (Placement $placed): PlacedWidget => new PlacedWidget($placed->widget()->name(), isHidden: $placed->isHiddenByDefault), $dashboard->widgets());
    }

    /** @return Builder<DashboardLayout> */
    private function own(PageResource $dashboard): Builder
    {
        return DashboardLayout::query()->where($this->key($dashboard));
    }

    /** @return array{user_id: int|string, panel: string, dashboard: string} */
    private function key(PageResource $dashboard): array
    {
        return ['user_id' => Auth::id() ?? abort(401), 'panel' => $this->tenant->placeIn($this->panel->id), 'dashboard' => $dashboard->path()];
    }
}
