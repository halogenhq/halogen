<?php

declare(strict_types=1);

namespace Halogen\Security;

use InvalidArgumentException;

/**
 * How long a request holds its session, and how long another of it waits, in seconds.
 *
 * @internal
 */
final readonly class SessionLock
{
    public function __construct(public int $seconds = 10, public int $wait = 10)
    {
        if ($seconds < 1 || $wait < 0) {
            throw new InvalidArgumentException('A session is held for a second at least, and waited for no less than zero.');
        }
    }
}
