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
        // #region panels/branding/colors-3
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->colors(Colors::make()->primary('#3654d5'));
        // #endregion panels/branding/colors-3
    }

    public static function name(): Panel
    {
        // #region panels/branding/name
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->brandName('Shop');
        // #endregion panels/branding/name
    }

    public static function logo(): Panel
    {
        // #region panels/branding/logo
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->brandLogo('/logo.svg')
            ->darkModeBrandLogo('/logo-dark.svg')
            ->brandLogoHeight('1.75rem')
            ->brandLogoCollapsed('/logo-mark.svg');
        // #endregion panels/branding/logo
    }

    public static function browserIcons(): Panel
    {
        // #region panels/branding/browser-icons
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->favicon('/favicon.svg')
            ->touchIcon('/apple-touch-icon.png');
        // #endregion panels/branding/browser-icons
    }

    public static function manifest(): Panel
    {
        // #region panels/branding/manifest
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->manifest()
            ->themeColor(ThemeColor::make('#fafaf9')->dark('#10110f'));
        // #endregion panels/branding/manifest
    }

    public static function density(): Panel
    {
        // #region panels/branding/density
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->density(Density::Compact);
        // #endregion panels/branding/density
    }

    public static function lightOnly(): Panel
    {
        // #region panels/branding/light-only
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->defaultThemeMode(ThemeMode::Light)
            ->withoutThemeSwitcher();
        // #endregion panels/branding/light-only
    }

    public static function environment(): Panel
    {
        // #region panels/branding/environment-indicator
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->environmentIndicator();
        // #endregion panels/branding/environment-indicator
    }

    public static function sidebarWidth(): Panel
    {
        // #region panels/branding/sidebar-width
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->sidebar(Sidebar::make()->width('18rem')->collapsedWidth('4rem'));
        // #endregion panels/branding/sidebar-width
    }

    public static function fullyCollapsible(): Panel
    {
        // #region panels/branding/fully-collapsible
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->sidebar(Sidebar::make()->fullyCollapsible());
        // #endregion panels/branding/fully-collapsible
    }

    public static function breakpoint(): Panel
    {
        // #region panels/branding/sidebar-breakpoint
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->sidebar(Sidebar::make()->breakpoint(ScreenSize::Md));
        // #endregion panels/branding/sidebar-breakpoint
    }
}
