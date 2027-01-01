<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Illuminate\Support\Facades\Queue;
use PHPUnit\Framework\Assert;

/** For the tests of an application, over the queue's fake. */
trait AssertsWebhooks
{
    /** @param class-string<SendsWebhook> $event */
    public static function assertWebhookSent(string $event): void
    {
        $name = $event::webhookName();
        $isSent = Queue::pushed(SendEvent::class, fn (SendEvent $job): bool => $job->event === $name)->isNotEmpty();
        Assert::assertTrue($isSent, "No webhook was sent for [{$event}].");
    }
}
