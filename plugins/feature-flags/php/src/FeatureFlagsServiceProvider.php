<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

final class FeatureFlagsServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        $this->loadJsonTranslationsFrom(__DIR__.'/../lang');
        Gate::policy(Flag::class, FeatureFlagsPolicy::class);
        Gate::policy(StoredValue::class, FeatureFlagsPolicy::class);
    }
}
