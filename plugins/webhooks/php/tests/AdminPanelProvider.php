<?php

declare(strict_types=1);

namespace Halogen\Webhooks\Tests;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Webhooks\Sender;
use Halogen\Webhooks\Webhooks;
use Illuminate\Support\Facades\Gate;

final class AdminPanelProvider extends PanelProvider
{
    public function register(): void
    {
        $this->booting(function (): void {
            Gate::define('open-admin', fn (Member $user): bool => true);
            Gate::define('viewWebhooks', fn (Member $user): bool => $user->sees);
            Gate::define('manageWebhooks', fn (Member $user): bool => $user->manages);
        });
    }

    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->localeUsing(fn (): string => app()->getLocale())
            ->plugins([
                Webhooks::make()
                    ->events([PostPublished::class])
                    ->senders([Sender::make('mailer')->label('Mailer')->eventAt('type')->searchableAt(['email', 'message.id'])])
                    // No name server answers for it.
                    ->privateHosts(['partner.example'])
                    ->disableAfter(2),
            ]);
    }
}
