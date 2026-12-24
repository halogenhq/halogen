<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Plugins;

use Halogen\Colors;
use Halogen\EnvironmentIndicator;
use Halogen\Font;
use Halogen\Icons\IconSet;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Density;
use Halogen\Schema\Icon;
use Halogen\Schema\IconAlias;
use Halogen\Schema\ThemeMode;
use Halogen\Schema\Width;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Admin\UserResource;
use Halogen\Theme;
use Halogen\ThemeColor;

final class WorkshopPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('workshop')->renderer(PlainRenderer::class)->accessFor('open-admin')->stylesheet('/build/print.css')
            ->resources([UserResource::class])
            ->plugins([(new Redirects)->cluster(WebsiteCluster::class)])
            ->brandName('The "Workshop"')->brandLogo('/logo.svg')->darkModeBrandLogo('/logo-dark.svg')->brandLogoHeight('1.75rem')->brandLogoCollapsed('/mark.svg')
            ->favicon('/favicon.svg?v="2"')->touchIcon('/touch.png')->manifest()->themeColor(ThemeColor::make('#fafaf9')->dark('#10110f'))
            ->colors(Colors::make()->primary('#1447e6')->register('teal', 'teal'))
            ->font(Font::make('Lexend')->url('/fonts/lexend.css'))
            ->defaultThemeMode(ThemeMode::Dark)
            ->environmentIndicatorUsing(fn (string $environment): EnvironmentIndicator => EnvironmentIndicator::make($environment)->color(new CustomColor('teal')))
            ->iconSet(IconSet::make('shop', __DIR__.'/icons.json')->icon(IconAlias::DashboardNavigationItem, new CustomIcon('shop-mark'))->icon(IconAlias::UserMenuLogoutButton, new CustomIcon('shop-sneaky')))
            ->icon(IconAlias::TablesSearchField, Icon::Binoculars)
            ->themePreset(Theme::make('soft', contract: 3, directory: __DIR__.'/theme')->density(Density::Compact)->colors(Colors::make()->primary('#7c3aed')->success('#0d9488')))
            ->simplePageMaxContentWidth(Width::Lg);
    }
}
