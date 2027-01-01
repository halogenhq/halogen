<?php

declare(strict_types=1);

namespace App\Jobs;

use App\Enums\SubscriberStatus;
use App\Models\Subscriber;
use Illuminate\Support\Str;
use Spatie\WebhookClient\Jobs\ProcessWebhookJob;

/**
 * Stops the newsletter to an address that its provider says refuses mail, in each title that it subscribes to. The editors
 * may run it again for the same call.
 */
final class ProcessNewsletterCall extends ProcessWebhookJob
{
    public function handle(): void
    {
        $payload = $this->webhookCall->payload ?? [];
        $email = $payload['email'] ?? null;
        if (($payload['type'] ?? null) === 'bounce' && is_string($email)) {
            Subscriber::query()->where('email', Str::lower($email))->update(['status' => SubscriberStatus::Bounced]);
        }
    }
}
