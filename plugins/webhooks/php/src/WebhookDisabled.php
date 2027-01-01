<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Illuminate\Contracts\Events\ShouldDispatchAfterCommit;
use Illuminate\Foundation\Events\Dispatchable;

/** The plugin turned a webhook off, since its deliveries kept failing. Listen to it to tell somebody. */
final readonly class WebhookDisabled implements ShouldDispatchAfterCommit
{
    use Dispatchable;

    /** @param int $failures How many deliveries in a row failed. */
    public function __construct(public int $id, public string $name, public string $url, public ?string $tenant, public int $failures) {}
}
