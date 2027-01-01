<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;
use Spatie\WebhookServer\Events\FinalWebhookCallFailedEvent;
use Spatie\WebhookServer\Events\WebhookCallFailedEvent;
use Spatie\WebhookServer\Events\WebhookCallSucceededEvent;

final class WebhooksServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        $this->loadJsonTranslationsFrom(__DIR__.'/../lang');
        $this->loadMigrationsFrom(__DIR__.'/../database/migrations');
        Gate::policy(Endpoint::class, WebhookPolicy::class);
        Gate::policy(Delivery::class, WebhookCallPolicy::class);
        Gate::policy(ReceivedCall::class, WebhookCallPolicy::class);
        Event::listen([WebhookCallSucceededEvent::class, WebhookCallFailedEvent::class], [RecordDelivery::class, 'tried']);
        Event::listen(FinalWebhookCallFailedEvent::class, [RecordDelivery::class, 'failed']);
    }
}
