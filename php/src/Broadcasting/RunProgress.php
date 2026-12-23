<?php

declare(strict_types=1);

namespace Halogen\Broadcasting;

use Halogen\Panels;
use Halogen\Transfers\Origin;
use Illuminate\Support\Facades\Auth;

/**
 * Tells the open pages of the user who started a queued run that it is further.
 *
 * @internal
 */
final readonly class RunProgress
{
    public function __construct(private Panels $panels) {}

    public function tell(Origin $origin, string $run): void
    {
        $panel = $this->panels->get($origin->panel);
        if (ReverbServer::of($panel) === null) {
            return;
        }
        $user = Auth::createUserProvider(config()->string("auth.guards.{$panel->guard}.provider"))?->retrieveById($origin->user);
        $channel = $user === null ? null : Channels::user($this->panels, $user);
        if ($channel !== null) {
            event(new QueuedRunMoved($channel, $run));
        }
    }
}
