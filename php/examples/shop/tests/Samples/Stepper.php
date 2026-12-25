<?php

declare(strict_types=1);

namespace Tests\Samples;

use App\Admin\ProductResource;
use Docs\Components\ProductResource as SteppedResource;
use Docs\Components\Snippets;
use Illuminate\Support\Facades\File;
use Illuminate\Support\Facades\ParallelTesting;
use Tests\ServesPanel;

/** The products whose stock the custom component edits, with the files that a build writes. */
final class Stepper
{
    public static function serve(): void
    {
        self::publish('build/halogen-extensions/extensions.js', 'halogen/elements.js');
        app()->bind(ProductResource::class, SteppedResource::class);
        ServesPanel::serve(Snippets::both()->resources([ProductResource::class]));
    }

    public static function publish(string ...$files): void
    {
        // Each process of a parallel run empties a directory of its own.
        $public = storage_path('framework/testing/components'.ParallelTesting::token());
        File::deleteDirectory($public);
        foreach ($files as $file) {
            File::ensureDirectoryExists(dirname("{$public}/{$file}"));
            File::put("{$public}/{$file}", '');
        }
        app()->usePublicPath($public);
    }
}
