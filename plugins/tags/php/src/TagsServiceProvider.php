<?php

declare(strict_types=1);

namespace Halogen\Tags;

use Illuminate\Support\ServiceProvider;

final class TagsServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        $this->loadJsonTranslationsFrom(__DIR__.'/../lang');
    }
}
