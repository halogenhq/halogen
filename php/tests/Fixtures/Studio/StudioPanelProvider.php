<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio;

use Halogen\AssetModule;
use Halogen\Navigation\MenuItem;
use Halogen\Navigation\NavigationGroup;
use Halogen\Navigation\NavigationItem;
use Halogen\Navigation\Sidebar;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;
use Halogen\Schema\SubNavigationPosition;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Admin\UserResource;
use Halogen\Tests\Fixtures\Models\User;

final class StudioPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('studio')->renderer(PlainRenderer::class)->accessFor('open-admin')
            ->resources([StoryResource::class, UserResource::class, TagResource::class, SketchResource::class])
            ->pages([SettingsPage::class, AboutPage::class, CalendarPage::class])
            ->navigationGroups([
                NavigationGroup::make('Newsroom')->icon(Icon::Newspaper)->collapsible(),
                NavigationGroup::make('Administration')->icon(Icon::Settings)->collapsed(),
                NavigationGroup::make('Empty'),
            ])
            ->navigationItems([
                NavigationItem::make('New story')->urlUsing(fn (User $user): string => StoryResource::createUrl())->group('Newsroom')->sort(1)->icon(Icon::FilePlus)->visibleFor('change-settings'),
                NavigationItem::for(UserResource::class)->group('Newsroom')->parentItem(StoryResource::class)->icon(Icon::Users)
                    ->badgeUsing(fn (User $user): ?NavigationBadge => $user->role === 'admin' ? new NavigationBadge((string) User::query()->count()) : null),
                NavigationItem::make('Analytics')->url('https://analytics.example.com')->group('Reports')->openUrlInNewTab(),
            ])
            ->userMenuItems([MenuItem::make('Style guide')->url('/style-guide')->icon(Icon::BookOpen)->openUrlInNewTab(), MenuItem::make('Nowhere')->urlUsing(fn (User $user): ?string => null)])
            ->userMenuItems([MenuItem::action(PurgeCache::class)->color(Color::Danger)])
            ->sidebar(Sidebar::make()->fullyCollapsible()->width('18rem'))
            ->assetModules([AssetModule::make('/build/studio/extensions.js')->components(['Postcard', 'MapPicker', 'StatusWheel', 'Lamp', 'Dial', 'MapThumb', 'Face', 'Bar'])->pages(['Calendar'])->stylesheets(['/build/studio/extensions.css'])])
            ->subNavigationPosition(SubNavigationPosition::Top)
            ->withoutUnsavedChangesAlerts();
    }
}
