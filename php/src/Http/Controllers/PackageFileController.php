<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\PackageFiles;
use Halogen\Http\StaticFile;
use Halogen\Panels;

/**
 * A file of a plugin or a theme, which every visitor of the panel may read.
 *
 * @internal
 */
final class PackageFileController
{
    public function __invoke(Panels $panels, string $file, string $panel, string $namespace): StaticFile
    {
        $directory = $panels->get($panel)->packages()[$namespace] ?? abort(404);

        return (new PackageFiles($directory))->serve($file) ?? abort(404);
    }
}
