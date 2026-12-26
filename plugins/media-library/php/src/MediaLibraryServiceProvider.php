<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary;

use Illuminate\Support\ServiceProvider;

final class MediaLibraryServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        $this->loadJsonTranslationsFrom(__DIR__.'/../lang');
        $this->loadRoutesFrom(__DIR__.'/../routes/files.php');
    }
}
