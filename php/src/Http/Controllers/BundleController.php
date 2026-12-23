<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\PackageFiles;
use Halogen\Http\StaticFile;
use Halogen\Panels;

/** @internal */
final class BundleController
{
    public function __invoke(Panels $panels, string $file, string $renderer): StaticFile
    {
        $directory = $panels->renderer($renderer)->directory ?? abort(404);

        return (new PackageFiles($directory))->serve($file, isNamedByContent: str_starts_with($file, 'assets/')) ?? abort(404);
    }
}
