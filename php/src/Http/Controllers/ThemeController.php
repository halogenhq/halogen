<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\StaticFile;
use Halogen\Panels;

/**
 * The application's own stylesheet, where the web server leaves the public directory to Laravel.
 *
 * @internal
 */
final class ThemeController
{
    public function __invoke(Panels $panels, string $panel): StaticFile
    {
        $path = public_path((string) $panels->get($panel)->look->theme);
        abort_unless(is_file($path), 404);

        return new StaticFile('text/css; charset=utf-8', (string) file_get_contents($path));
    }
}
