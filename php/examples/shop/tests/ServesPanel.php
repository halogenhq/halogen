<?php

declare(strict_types=1);

namespace Tests;

use App\Admin\ProductTranslations;
use App\Enums\Role;
use Halogen\AssetModule;
use Halogen\Http\PanelRoutes;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Panels;
use Halogen\React\React;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Support\Facades\Route;
use Illuminate\Support\Facades\Session;

use function Pest\Laravel\actingAs;

/** Serves a sample's panel in the place of Shop's. */
final class ServesPanel
{
    /** @param Panel|class-string<PanelProvider> $panel */
    public static function serve(Panel|string $panel): void
    {
        app()->forgetInstance(Panels::class);
        $panel = is_string($panel) ? (new $panel(app()))->panel() : $panel;
        if ($panel->definition()->languages->content === []) {
            // The shop translates its products, which a sample's panel leaves to the page on languages.
            $panel->contentLocale('en', 'English')->contentLocale('vi', 'Vietnamese')->translationDriver(ProductTranslations::class);
        }
        if ($panel->definition()->renderer !== null && ! $panel->hasPlugin('stock-alerts')) {
            // The field of the products' reorder points, which Stock alerts brings, without its notice.
            $panel->assetModules([
                AssetModule::embedded('reorder-points', resource_path('halogen/stock-alerts'), 'stock-alerts.js')
                    ->schema(1)
                    ->components(['StockAlertsReorderPoint']),
            ]);
        }
        $provider = new class(app(), $panel) extends PanelProvider
        {
            public function __construct(Application $app, private readonly Panel $panel)
            {
                parent::__construct($app);
            }

            public function panel(): Panel
            {
                return $this->panel;
            }
        };
        $provider->boot(app(Panels::class), app(PanelRoutes::class));
        Route::getRoutes()->refreshNameLookups();
        TestCase::assertPanelBoots($provider->panel()->definition()->id);
    }

    // Another user's session holds the hash of that user's password.
    public static function signIn(Role $role): void
    {
        Session::flush();
        actingAs(member($role));
    }

    public static function panel(): Panel
    {
        return Panel::make('admin')->renderer(React::class)->accessFor('open-admin');
    }
}
