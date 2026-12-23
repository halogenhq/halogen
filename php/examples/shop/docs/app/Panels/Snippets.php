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
        // #region panels/index/multiple-panels-5
        return Panel::make('warehouse')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->domain('warehouse.example.com')
            ->path('/');
        // #endregion panels/index/multiple-panels-5
    }

    public static function elsewhere(): Panel
    {
        // #region panels/index/home-url
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->homeUrl('https://shop.example.com');
        // #endregion panels/index/home-url
    }

    public static function linked(): Panel
    {
        // #region panels/index/multiple-panels-4
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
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
        // #region panels/index/multiple-panels-7
        return Panel::make('warehouse')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->pages([RatesPage::class]);
        // #endregion panels/index/multiple-panels-7
    }

    public static function timed(): Panel
    {
        // #region panels/index/middleware-2
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->middleware([ServerTiming::class]);
        // #endregion panels/index/middleware-2
    }

    public static function uncached(): Panel
    {
        // #region panels/index/middleware-3
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->middleware(['cache.headers:private;no_cache'])
            ->authMiddleware(['cache.headers:private;no_store']);
        // #endregion panels/index/middleware-3
    }

    public static function large(): Panel
    {
        // #region panels/index/errors-1
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->errorNotification(
                413,
                title: 'Too large to save',
                body: 'Each product photo must be under 8 MB. Resize it and try again.',
            );
        // #endregion panels/index/errors-1
    }

    public static function errorPages(): Panel
    {
        // #region panels/index/without-error-notifications
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->withoutErrorNotifications();
        // #endregion panels/index/without-error-notifications
    }

    public static function refusal(): Panel
    {
        // #region panels/index/errors-3
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->translations('en', resource_path('messages/en.json'));
        // #endregion panels/index/errors-3
    }
}
