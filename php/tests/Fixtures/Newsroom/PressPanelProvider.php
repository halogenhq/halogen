<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Navigation\NavigationBuilder;
use Halogen\Navigation\NavigationGroup;
use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;

/** A panel with tenants whose sidebar depends on the user. */
final class PressPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('press')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)
            ->resources([IssueResource::class])->pages([MastheadPage::class])
            ->navigationUsing(fn (NavigationBuilder $navigation, Editor $user): NavigationBuilder => $navigation
                ->items([NavigationItem::make("{$user->name}'s desk")->url('/desk')])
                ->group(NavigationGroup::make('Print')->collapsible(), [NavigationItem::for(IssueResource::class), NavigationItem::for(PressCluster::class)]));
    }
}
