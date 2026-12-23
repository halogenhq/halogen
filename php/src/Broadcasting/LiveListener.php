<?php

declare(strict_types=1);

namespace Halogen\Broadcasting;

/**
 * An event that a page's prop follows, on a private channel.
 *
 * @internal
 */
final readonly class LiveListener
{
    /** @param string $event The class of one of the application's, or the name that one of the panel's arrives under. */
    public function __construct(public string $channel, public string $event) {}
}
