<?php

declare(strict_types=1);

namespace Docs\Appearance;

use Halogen\Colors;
use Halogen\Navigation\Sidebar;
use Halogen\Panel;
use Halogen\React\React;
use Halogen\Schema\Density;
use Halogen\Schema\ScreenSize;
use Halogen\Schema\ThemeMode;
use Halogen\ThemeColor;

final class Snippets
{
    public static function primary(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/branding/colors-3
            ->colors(Colors::make()->primary('#3654d5'));
        // #endregion panels/branding/colors-3
    }

    public static function name(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/branding/name
            ->brandName('Shop');
        // #endregion panels/branding/name
    }

    public static function logo(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/branding/logo
            ->brandLogo('/logo.svg')
            ->darkModeBrandLogo('/logo-dark.svg')
            ->brandLogoHeight('1.75rem')
            ->brandLogoCollapsed('/logo-mark.svg');
        // #endregion panels/branding/logo
    }

    public static function browserIcons(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/branding/browser-icons
            ->favicon('/favicon.svg')
            ->touchIcon('/apple-touch-icon.png');
        // #endregion panels/branding/browser-icons
    }

    public static function manifest(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/branding/manifest
            ->manifest()
            ->themeColor(ThemeColor::make('#fafaf9')->dark('#10110f'));
        // #endregion panels/branding/manifest
    }

    public static function density(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/branding/density
            ->density(Density::Compact);
        // #endregion panels/branding/density
    }

    public static function lightOnly(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/branding/light-only
            ->defaultThemeMode(ThemeMode::Light)
            ->withoutThemeSwitcher();
        // #endregion panels/branding/light-only
    }

    public static function environment(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/branding/environment-indicator
            ->environmentIndicator();
        // #endregion panels/branding/environment-indicator
    }

    public static function sidebarWidth(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/branding/sidebar-width
            ->sidebar(Sidebar::make()->width('18rem')->collapsedWidth('4rem'));
        // #endregion panels/branding/sidebar-width
    }

    public static function fullyCollapsible(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/branding/fully-collapsible
            ->sidebar(Sidebar::make()->fullyCollapsible());
        // #endregion panels/branding/fully-collapsible
    }

    public static function breakpoint(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/branding/sidebar-breakpoint
            ->sidebar(Sidebar::make()->breakpoint(ScreenSize::Md));
        // #endregion panels/branding/sidebar-breakpoint
    }
}
