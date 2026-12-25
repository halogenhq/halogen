<?php

declare(strict_types=1);

namespace Halogen\Settings;

use Halogen\Tenancy\CurrentTenant;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\ServiceProvider;
use LogicException;
use Spatie\LaravelSettings\Events\LoadingSettings;
use Spatie\LaravelSettings\Events\SavingSettings;
use Spatie\LaravelSettings\Events\SettingsLoaded;
use Spatie\LaravelSettings\Settings;
use WeakMap;

final class SettingsServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        $this->loadJsonTranslationsFrom(__DIR__.'/../lang');

        /** @var WeakMap<Settings, string> $tenants The one that each object was loaded for. */
        $tenants = new WeakMap;
        Event::listen(function (LoadingSettings $event): void {
            if (self::isPerTenant($event->settingsClass)) {
                self::tenant($event->settingsClass);
            }
        });
        Event::listen(function (SettingsLoaded $event) use ($tenants): void {
            if (self::isPerTenant($event->settings::class)) {
                $tenants[$event->settings] = self::tenant($event->settings::class);
            }
        });
        Event::listen(function (SavingSettings $event) use ($tenants): void {
            if (self::isPerTenant($event->settings::class) && self::tenant($event->settings::class) !== ($tenants[$event->settings] ?? null)) {
                throw new LogicException($event->settings::class.' was loaded for another tenant.');
            }
        });

        // laravel-settings gives one object for the whole request, and `CurrentTenant::run()` changes the tenant within it.
        $held = [];
        $this->app->beforeResolving(Settings::class, function (string $settings, array $parameters, Application $app) use (&$held): void {
            if (! self::isPerTenant($settings)) {
                return;
            }
            $tenant = $app->make(CurrentTenant::class)->get()?->getKey();
            if (array_key_exists($settings, $held) && $held[$settings] !== $tenant) {
                $app->forgetInstance($settings);
            }
            $held[$settings] = $tenant;
        });
    }

    private static function isPerTenant(string $settings): bool
    {
        return in_array(PerTenant::class, class_uses_recursive($settings), true);
    }

    private static function tenant(string $settings): string
    {
        $tenant = app(CurrentTenant::class)->get() ?? throw new LogicException("{$settings} holds the settings of a tenant, and there is none here. Run the code in `CurrentTenant::run()`.");

        return "{$tenant->getKey()}";
    }
}
