<?php

declare(strict_types=1);

namespace Docs\Panels;

use App\Admin\OrderResource;
use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\React\React;
use Halogen\Schema\Icon;

final class Snippets
{
    public static function ownHost(): Panel
    {
        return Panel::make('warehouse')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/index/multiple-panels-5
            ->domain('warehouse.example.com')
            ->path('/');
        // #endregion panels/index/multiple-panels-5
    }

    public static function elsewhere(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/index/home-url
            ->homeUrl('https://shop.example.com');
        // #endregion panels/index/home-url
    }

    public static function linked(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/index/multiple-panels-4
            ->resources([OrderResource::class])
            ->navigationItems([
                NavigationItem::make('Packing table')
                    ->urlUsing(fn (): string => OrderResource::indexUrl(panel: 'warehouse'))
                    ->icon(Icon::Package)
                    ->group('Sales'),
            ]);
        // #endregion panels/index/multiple-panels-4
    }

    public static function rates(): Panel
    {
        return Panel::make('warehouse')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/index/multiple-panels-7
            ->pages([RatesPage::class]);
        // #endregion panels/index/multiple-panels-7
    }

    public static function timed(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/index/middleware-2
            ->middleware([ServerTiming::class]);
        // #endregion panels/index/middleware-2
    }

    public static function uncached(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/index/middleware-3
            ->middleware(['cache.headers:private;no_cache'])
            ->authMiddleware(['cache.headers:private;no_store']);
        // #endregion panels/index/middleware-3
    }

    public static function large(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/index/errors-1
            ->errorNotification(
                413,
                title: 'Too large to save',
                body: 'Each product photo must be under 8 MB. Resize it and try again.',
            );
        // #endregion panels/index/errors-1
    }

    public static function errorPages(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/index/without-error-notifications
            ->withoutErrorNotifications();
        // #endregion panels/index/without-error-notifications
    }

    public static function refusal(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/index/errors-3
            ->translations('en', resource_path('messages/en.json'));
        // #endregion panels/index/errors-3
    }
}
