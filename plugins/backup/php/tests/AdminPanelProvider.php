<?php

declare(strict_types=1);

namespace Halogen\Backup\Tests;

use Halogen\Api\Api;
use Halogen\Backup\Backup;
use Halogen\Mcp\Mcp;
use Halogen\Panel;
use Halogen\PanelProvider;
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
            Gate::define('viewBackups', fn (Member $user): bool => ! in_array($user->name, ['Reader', 'Stray'], true));
            Gate::define('manageBackups', fn (Member $user): bool => in_array($user->name, ['Manager', 'Stray'], true));
            Gate::define('downloadBackups', fn (Member $user): bool => in_array($user->name, ['Manager', 'Stray'], true));
        });
    }

    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->localeUsing(fn (): string => app()->getLocale())
            ->databaseNotifications()
            ->activityLog()
            ->activityLogPageFor('open-admin')
            ->accessTokens()
            ->api(Api::make())
            ->mcp(Mcp::make())
            ->plugins([Backup::make()->navigationGroup('Administration')])
            ->resourcesUsing(fn (Resource $resource, ResourceAdditions $additions) => $additions->openToAi());
    }
}
