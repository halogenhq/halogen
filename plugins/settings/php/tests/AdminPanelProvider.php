<?php

declare(strict_types=1);

namespace Halogen\Settings\Tests;

use Halogen\Api\Api;
use Halogen\Mcp\Mcp;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Illuminate\Support\Facades\Gate;

final class AdminPanelProvider extends PanelProvider
{
    public function register(): void
    {
        $this->booting(function (): void {
            Gate::define('open-admin', fn (Member $user): bool => true);
            Gate::define('viewPayments', fn (Member $user): bool => $user->name !== 'Reader');
            Gate::define('managePayments', fn (Member $user): bool => $user->name === 'Manager');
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
            ->pages([PaymentsPage::class, OpenPage::class]);
    }
}
