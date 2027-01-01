<?php

declare(strict_types=1);

namespace Halogen\Webhooks\Tests;

use Spatie\WebhookClient\Jobs\ProcessWebhookJob;

/** What the application does with a mailer's call. */
final class ProcessMailerCall extends ProcessWebhookJob
{
    public function handle(): void {}
}
