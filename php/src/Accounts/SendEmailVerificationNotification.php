<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Illuminate\Auth\Events\Registered;
use Illuminate\Auth\Listeners\SendEmailVerificationNotification as Listener;

/**
 * Laravel's listener, but for a registration on a panel's page, which sends the link of the panel's own route itself.
 *
 * @internal
 */
final class SendEmailVerificationNotification extends Listener
{
    public function handle(Registered $event): void
    {
        if (request()->routeIs('halogen.*.register.store')) {
            return;
        }
        parent::handle($event);
    }
}
