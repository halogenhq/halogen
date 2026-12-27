<?php

declare(strict_types=1);

namespace Halogen\Maps;

use Illuminate\Support\ServiceProvider;

final class MapsServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        $this->loadJsonTranslationsFrom(__DIR__.'/../lang');
    }
}
