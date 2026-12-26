<?php

declare(strict_types=1);

namespace Docs\Languages;

use App\Admin\OrderResource;
use App\Models\User;
use Halogen\I18n\ChosenLocale;
use Halogen\Panel;
use Halogen\React\React;
use Illuminate\Http\Request;

final class Snippets
{
    public static function vietnamese(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region panels/languages/vietnamese
            ->locale('vi');
        // #endregion panels/languages/vietnamese
    }

    public static function spanish(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region panels/languages/1
            ->translations('es', resource_path('messages/es.json'))
            ->locale('es');
        // #endregion panels/languages/1
    }

    public static function arabic(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region panels/languages/3
            ->translations('ar', resource_path('messages/ar.json'))
            ->locale('ar');
        // #endregion panels/languages/3
    }

    public static function reworded(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region panels/languages/4
            ->translations('en', resource_path('messages/en.json'));
        // #endregion panels/languages/4
    }

    public static function choice(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region panels/languages/7
            ->translations('es', resource_path('messages/es.json'))
            ->locales(['en', 'es'])
            // The member's saved choice, or else the one this browser keeps.
            ->localeUsing(fn (Request $request): ?string => $request->user()->locale ?? ChosenLocale::of($request))
            ->onLocaleChanged(function (User $user, string $locale): void {
                $user->forceFill(['locale' => $locale])->save();
            });
        // #endregion panels/languages/7
    }

    public static function request(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region panels/languages/6
            ->translations('es', resource_path('messages/es.json'))
            ->localeUsing(fn (Request $request): ?string => $request->user()->locale ?? $request->getPreferredLanguage(['en', 'es']));
        // #endregion panels/languages/6
    }

    public static function newYork(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region panels/languages/time-zones-1
            ->timezone('America/New_York');
        // #endregion panels/languages/time-zones-1
    }

    public static function zones(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region panels/languages/time-zones-2
            ->timezone('America/New_York')
            ->timezoneUsing(fn (Request $request): ?string => $request->user()?->timezone);
        // #endregion panels/languages/time-zones-2
    }

    public static function spain(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region panels/languages/time-zones-6
            ->formattingLocale('es-ES');
        // #endregion panels/languages/time-zones-6
    }

    public static function browser(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region panels/languages/browser-format
            ->formattingLocaleUsing(fn (Request $request): string => str_replace('_', '-', $request->getLanguages()[0] ?? ''));
        // #endregion panels/languages/browser-format
    }

    public static function columns(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region panels/languages/12
            ->translations('es', resource_path('messages/es.json'))
            ->locale('es');
        // #endregion panels/languages/12
    }

    public static function menu(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region panels/navigation/user-menu-2
            ->translations('es', resource_path('messages/es.json'))
            ->locales(['en', 'es']);
        // #endregion panels/navigation/user-menu-2
    }

    public static function orders(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region widgets/dashboards/9
            ->resources([OrderResource::class])
            ->homeUrlUsing(fn (): string => OrderResource::indexUrl());
        // #endregion widgets/dashboards/9
    }
}
