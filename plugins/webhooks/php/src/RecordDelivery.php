<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Closure;
use Illuminate\Support\Facades\DB;
use Spatie\WebhookServer\Events\FinalWebhookCallFailedEvent;
use Spatie\WebhookServer\Events\WebhookCallEvent;
use Spatie\WebhookServer\Events\WebhookCallFailedEvent;
use Spatie\WebhookServer\Events\WebhookCallSucceededEvent;

/** Keeps each try of a delivery as Spatie's events tell it, and turns a webhook off whose deliveries keep failing. */
final readonly class RecordDelivery
{
    public function __construct(private Installed $installed) {}

    /** Keeps the try, which ends the count of its webhook's failures when it arrived. */
    public function tried(WebhookCallSucceededEvent|WebhookCallFailedEvent $event): void
    {
        $this->on($event, function (Delivery $delivery) use ($event): void {
            $isDelivered = $event instanceof WebhookCallSucceededEvent;
            $status = $event->response?->status();
            $error = $status === null ? $event->errorMessage : "HTTP {$status}";
            $attempt = $delivery->tries()->create([
                'number' => $delivery->attempts + 1,
                'response_status' => $status,
                'response_body' => self::text($event->response?->body()),
                'error' => $isDelivered ? null : self::text($error),
                'duration_ms' => (int) round(($event->transferStats?->getTransferTime() ?? 0) * 1000),
            ]);
            $delivery->update([
                'attempts' => $attempt->number,
                'response_status' => $status,
                ...$isDelivered ? ['status' => DeliveryStatus::Delivered, 'finished_at' => now()] : [],
            ]);
            if ($isDelivered && $delivery->event !== Webhooks::TEST) {
                Endpoint::query()->whereKey($delivery->endpoint_id)->where('failures', '>', 0)->update(['failures' => 0, 'failing_since' => null]);
            }
        });
    }

    /** Ends a delivery whose last try failed, and counts it against its webhook. */
    public function failed(FinalWebhookCallFailedEvent $event): void
    {
        $this->on($event, function (Delivery $delivery): void {
            $delivery->update(['status' => DeliveryStatus::Failed, 'finished_at' => now()]);
            if ($delivery->event !== Webhooks::TEST) {
                $this->count($delivery->endpoint_id);
            }
        });
    }

    /**
     * The address was called, so an error is reported: a listener that threw it would have the job call it again.
     *
     * @param  Closure(Delivery): void  $write
     */
    private function on(WebhookCallEvent $event, Closure $write): void
    {
        if (! isset($event->meta['halogen.webhooks'])) {
            return;
        }
        rescue(fn () => DB::transaction(function () use ($event, $write): void {
            $delivery = Delivery::query()->whereKey($event->uuid)->lockForUpdate()->first();
            if ($delivery !== null) {
                $write($delivery);
            }
        }));
    }

    /**
     * A webhook goes off once enough deliveries in a row failed over at least a day, so a short outage leaves it on however
     * many events fell in it.
     */
    private function count(int $id): void
    {
        $webhook = Endpoint::query()->whereKey($id)->lockForUpdate()->first();
        if ($webhook === null || ! $webhook->is_active) {
            return;
        }
        $failures = $webhook->failures + 1;
        $since = $webhook->failing_since ?? now()->toImmutable();
        $most = $this->installed->of($webhook->tenant)->disableAfter;
        $isOver = $most !== null && $failures >= $most && $since->lessThanOrEqualTo(now()->subDay());
        $webhook->update(['failures' => $failures, 'failing_since' => $since, ...$isOver ? ['is_active' => false, 'disabled_at' => now()] : []]);
        if ($isOver) {
            WebhookDisabled::dispatch($webhook->id, $webhook->name, $webhook->url, $webhook->tenant, $failures);
        }
    }

    // PostgreSQL stores no NUL in text, and an answer may hold bytes that aren't text.
    private static function text(?string $answer): ?string
    {
        $text = str_replace("\0", '', mb_scrub($answer ?? '', 'UTF-8'));

        return $text === '' ? null : $text;
    }
}
