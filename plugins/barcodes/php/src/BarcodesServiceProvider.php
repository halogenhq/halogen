<?php

declare(strict_types=1);

namespace Halogen\Barcodes;

use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

final class BarcodesServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        $this->loadJsonTranslationsFrom(__DIR__.'/../lang');
        // Everyone in the panel, since each record and each label asks its own policy. The application may define its own.
        if (! Gate::has(Barcodes::ABILITY)) {
            Gate::define(Barcodes::ABILITY, fn (): bool => true);
        }
    }
}
