<?php

declare(strict_types=1);

namespace Halogen\Webhooks\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Network\Dns;
use Halogen\Testing\InteractsWithPanels;
use Halogen\Webhooks\AssertsWebhooks;
use Halogen\Webhooks\Endpoint;
use Halogen\Webhooks\WebhooksServiceProvider;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\ServiceProvider;
use Inertia\ServiceProvider as InertiaServiceProvider;
use Orchestra\Testbench\Attributes\WithMigration;
use Orchestra\Testbench\TestCase as Testbench;
use Spatie\WebhookClient\Models\WebhookCall;
use Spatie\WebhookClient\SignatureValidator\DefaultSignatureValidator;
use Spatie\WebhookClient\WebhookClientServiceProvider;
use Spatie\WebhookClient\WebhookProfile\ProcessEverythingWebhookProfile;
use Spatie\WebhookServer\WebhookServerServiceProvider;

#[WithMigration('laravel', 'queue')]
abstract class TestCase extends Testbench
{
    use AssertsWebhooks, InteractsWithPanels, RefreshDatabase;

    /** @var class-string<ServiceProvider> */
    protected const string PANEL = AdminPanelProvider::class;

    protected const string PARTNER = 'https://partner.example/hooks';

    protected const string SECRET = 's3cret-of-the-partner';

    /**
     * @param  Application  $app
     * @return list<class-string<ServiceProvider>>
     */
    protected function getPackageProviders($app): array
    {
        return [
            InertiaServiceProvider::class,
            HalogenServiceProvider::class,
            WebhookServerServiceProvider::class,
            WebhookClientServiceProvider::class,
            WebhooksServiceProvider::class,
            static::PANEL,
        ];
    }

    protected function defineDatabaseMigrations(): void
    {
        $this->loadMigrationsFrom(__DIR__.'/migrations');
    }

    /** @param Application $app */
    protected function defineEnvironment($app): void
    {
        // The plugin looks a partner's host up before it calls it, and a fake answers the call alone.
        $app->instance(Dns::class, new class extends Dns
        {
            public function addresses(string $host): array
            {
                return ['93.184.215.14'];
            }
        });
        $config = $app->make('config');
        $config->set('auth.providers.users.model', Member::class);
        $config->set('queue.default', 'sync');
        $config->set('database.connections.testing.foreign_key_constraints', true);
        $config->set('webhook-client.configs', [[
            'name' => 'mailer',
            'signing_secret' => 'shared',
            'signature_header_name' => 'Signature',
            'signature_validator' => DefaultSignatureValidator::class,
            'webhook_profile' => ProcessEverythingWebhookProfile::class,
            'webhook_model' => WebhookCall::class,
            'process_webhook_job' => ProcessMailerCall::class,
        ]]);
    }

    /** @param list<string> $events */
    protected function webhook(array $events = ['post.published'], string $url = self::PARTNER, ?string $tenant = null, bool $isActive = true): Endpoint
    {
        return Endpoint::query()->create([
            'tenant' => $tenant, 'name' => 'Partner', 'url' => $url, 'events' => $events, 'secret' => self::SECRET, 'is_active' => $isActive, 'failures' => 0,
        ]);
    }
}
