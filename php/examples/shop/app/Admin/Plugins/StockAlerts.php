<?php

declare(strict_types=1);

namespace App\Admin\Plugins;

// #region extending/build-a-plugin/3
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\AssetModule;
use Halogen\CurrentPanel;
use Halogen\HookComponent;
use Halogen\Panel;
use Halogen\Plugin;
use Halogen\Schema\RenderHook;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Routing\Router;
use InvalidArgumentException;

final class StockAlerts implements Plugin
{
    private RenderHook $place = RenderHook::SidebarNavEnd;

    public static function make(): self
    {
        return new self;
    }

    /** Shows the notice at another place than the end of the sidebar. */
    public function renderHook(RenderHook $place): self
    {
        $this->place = $place;

        return $this;
    }

    public function id(): string
    {
        return 'stock-alerts';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel
            ->renderHooks([
                HookComponent::make($this->place, 'StockAlertsNotice')
                    ->propsUsing(fn (): array => [
                        'count' => self::lowOnStock()->count(),
                        'threshold' => config()->integer('stock-alerts.threshold'),
                        'url' => route('halogen.'.CurrentPanel::id().'.stock-alerts.low-stock'),
                    ])
                    ->visibleFor('create', Product::class),
            ])
            ->authenticatedRoutes(fn (Router $router) => $router
                ->get('stock-alerts/low-stock', DownloadLowStock::class)
                ->name('stock-alerts.low-stock'))
            // #region extending/build-a-plugin/reorder-component
            ->assetModules([
                AssetModule::embedded('stock-alerts', resource_path('halogen/stock-alerts'), 'stock-alerts.js')
                    ->schema(1)
                    ->components(['StockAlertsNotice', 'StockAlertsReorderPoint'])
                    ->stylesheets(['stock-alerts.css']),
            ])
            // #endregion extending/build-a-plugin/reorder-component
            ->onBoot(function (): void {
                if (config()->integer('stock-alerts.threshold') < 1) {
                    throw new InvalidArgumentException('STOCK_ALERTS_THRESHOLD must be at least 1.');
                }
            });
    }

    // #region extending/build-a-plugin/reorder-low-on-stock
    /** @return Builder<Product> The active products with fewer units than their reorder point, or than the setting. */
    public static function lowOnStock(): Builder
    {
        return Product::query()
            ->where('status', ProductStatus::Active)
            ->whereRaw(
                'stock < coalesce((select reorder_below from stock_alert_reorder_points where product_id = products.id), ?)',
                [config()->integer('stock-alerts.threshold')],
            );
    }
    // #endregion extending/build-a-plugin/reorder-low-on-stock
}
// #endregion extending/build-a-plugin/3
