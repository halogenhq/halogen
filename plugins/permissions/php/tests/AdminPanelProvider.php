<?php

declare(strict_types=1);

namespace Halogen\Permissions\Tests;

use Halogen\Api\Api;
use Halogen\Mcp\Mcp;
use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Permissions\Permissions;
use Halogen\React\React;
use Halogen\Resource;
use Halogen\ResourceAdditions;
use Illuminate\Support\Facades\Gate;

final class AdminPanelProvider extends PanelProvider
{
    public function register(): void
    {
        $this->booting(function (): void {
            Gate::define('open-admin', fn (Member $user): bool => true);
            Gate::policy(Member::class, MemberPolicy::class);
        });
    }

    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->localeUsing(fn (): string => app()->getLocale())
            ->activityLog()
            ->accessTokens()
            ->api(Api::make())
            ->mcp(Mcp::make())
            ->navigationItems([NavigationItem::make('New post')->url('/admin/posts/create')->visibleFor('create', Post::class)])
            ->resources([MemberResource::class, PostResource::class])
            ->plugins([Permissions::make()->navigationGroup('Staff')])
            ->resourcesUsing(fn (Resource $resource, ResourceAdditions $additions) => $additions->openToAi());
    }
}
