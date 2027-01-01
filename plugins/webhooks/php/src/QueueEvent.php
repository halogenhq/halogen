<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

/** Reads what an event sends as it is dispatched, and queues it once the transaction around it commits. */
final class QueueEvent
{
    public function handle(SendsWebhook $event): void
    {
        $name = $event::webhookName();
        $tenant = $event instanceof SendsTenantWebhook ? Tenants::nameOf($event->webhookTenant()) : null;
        SendEvent::dispatch($name, $tenant, Delivery::bodyOf($name, $event->webhookPayload()))->afterCommit();
    }
}
