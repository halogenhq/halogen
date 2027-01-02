<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Programme;

use Halogen\Api\Api;
use Halogen\Assistant\Assistant;
use Halogen\Mcp\Mcp;
use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Schema\NavigationBadge;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Kiosk\FlyerResource;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Widgets\ListUrl;

/** A programme that anyone reads, with everything of a panel that a guest must not reach. */
final class ProgrammePanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('programme')->renderer(PlainRenderer::class)->accessFor('open-admin')->guestAccess()->filesDisk('local')
            ->savedViews()->databaseNotifications()->discussions('name')->broadcasting()
            ->activityLog()->activityLogPageFor('open-admin')->accessTokens()->api(Api::make())->mcp(Mcp::make())->assistant(Assistant::make())->screens()
            ->resources([PostResource::class, AuthorResource::class, CommentResource::class, FlyerResource::class])
            ->navigationItems([
                NavigationItem::make('Website')->url('https://example.com')->badgeUsing(fn (User $user): NavigationBadge => new NavigationBadge($user->name)),
                NavigationItem::make('Newsletter')->url('https://example.com/newsletter')->visibleFor('read-newsletter'),
                NavigationItem::make('Handbook')->url('https://example.com/handbook')->visibleFor('read-handbook'),
                NavigationItem::make('My page')->urlUsing(fn (User $user): string => "/people/{$user->id}"),
                NavigationItem::make('My posts')->urlUsing(fn (User $user): ListUrl => ListUrl::to(PostResource::class)->filter('author', $user->id)),
            ]);
    }
}
