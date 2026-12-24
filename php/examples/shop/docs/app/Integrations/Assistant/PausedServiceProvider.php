<?php

declare(strict_types=1);

namespace Docs\Integrations\Assistant;

// #region integrations/assistant/providers-provider-of-your-own
use Illuminate\Contracts\Events\Dispatcher;
use Illuminate\Foundation\Application;
use Illuminate\Support\ServiceProvider;
use Laravel\Ai\Ai;
use Laravel\Ai\Contracts\Providers\TextProvider;
use Laravel\Ai\Providers\OpenAiCompatibleProvider;

final class PausedServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        Ai::extend('paused', fn (Application $app, array $config): TextProvider => (new OpenAiCompatibleProvider($config, $app->make(Dispatcher::class)))
            ->useTextGateway(new Paused));
    }
}
// #endregion integrations/assistant/providers-provider-of-your-own
