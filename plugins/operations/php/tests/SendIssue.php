<?php

declare(strict_types=1);

namespace Halogen\Operations\Tests;

use Illuminate\Bus\Batchable;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;
use Illuminate\Queue\Middleware\SkipIfBatchCancelled;
use RuntimeException;

/** Fails until the mail server answers. */
final class SendIssue implements ShouldQueue
{
    use Batchable, Queueable;

    public static bool $isAnswering = false;

    /** @var list<string> */
    public static array $sent = [];

    public int $tries = 1;

    public function __construct(public readonly string $to = 'reader@example.com') {}

    /** @return list<object> */
    public function middleware(): array
    {
        return [new SkipIfBatchCancelled];
    }

    public function handle(): void
    {
        self::$isAnswering || throw new RuntimeException('The mail server refused the issue.');
        self::$sent[] = $this->to;
    }
}
