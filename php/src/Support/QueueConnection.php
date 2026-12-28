<?php

declare(strict_types=1);

namespace Halogen\Support;

/**
 * The connection that the panel's jobs go to.
 *
 * @internal
 */
final class QueueConnection
{
    public static function name(): string
    {
        return config()->string('queue.default');
    }

    /** The seconds after which it takes a job for lost and hands it out again. Null where another setting says it, as on SQS. */
    public static function retryAfter(): ?int
    {
        $seconds = config('queue.connections.'.self::name().'.retry_after');

        return is_numeric($seconds) ? (int) $seconds : null;
    }
}
