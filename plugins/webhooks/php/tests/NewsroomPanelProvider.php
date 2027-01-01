<?php

declare(strict_types=1);

namespace Halogen\Webhooks\Tests;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Webhooks\Sender;
use Halogen\Webhooks\Webhooks;
use Illuminate\Support\Facades\Gate;

/** A panel whose publications each keep their own webhooks. */
final class NewsroomPanelProvider extends PanelProvider
{
    public function register(): void
    {
        $this->booting(function (): void {
            Gate::define('open-newsroom', fn (Member $user): bool => true);
            Gate::define('viewWebhooks', fn (Member $user): bool => $user->sees);
            Gate::define('manageWebhooks', fn (Member $user): bool => $user->manages);
        });
    }

    public function panel(): Panel
    {
        return Panel::make('newsroom')
            ->renderer(React::class)
            ->accessFor('open-newsroom')
            ->tenant(Publication::class)
            ->plugins([
                Webhooks::make()
                    ->events([PostPublished::class, IssueSent::class])
                    ->senders([Sender::make('mailer')])
                    ->acrossTenants()
                    ->privateHosts(['partner.example']),
            ]);
    }
}
