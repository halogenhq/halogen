<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;
use Illuminate\Support\Facades\DB;
use LogicException;

/** Makes a delivery of an event for each webhook that asked for it. */
final class SendEvent implements ShouldQueue
{
    use Queueable;

    public int $tries = 3;

    /** @var list<int> */
    public array $backoff = [10, 60];

    public function __construct(public readonly string $event, public readonly ?string $tenant, public readonly string $body) {}

    public function handle(Installed $installed): void
    {
        if ($this->tenant === null && ! $installed->hasOneWithoutTenants()) {
            report(new LogicException("The event [{$this->event}] names no tenant, and only panels with tenants have webhooks. Implement ".SendsTenantWebhook::class.'.'));

            return;
        }
        $tries = $installed->of($this->tenant)->tries;
        $webhooks = Endpoint::query()->where('tenant', $this->tenant)->where('is_active', true)->get()
            ->filter(fn (Endpoint $webhook): bool => in_array($this->event, $webhook->events, true));
        // The deliveries are stored together before the first is queued, so a try of this job that fails has sent none of them.
        $deliveries = DB::transaction(fn () => $webhooks->map(fn (Endpoint $webhook): Delivery => $webhook->deliver($this->event, $this->body)));
        foreach ($deliveries as $delivery) {
            rescue(fn () => $delivery->queue($tries));
        }
    }
}
