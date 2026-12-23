<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\Catalog;
use Halogen\Http\StaticFile;

/** @internal */
final class CatalogController
{
    public function __invoke(string $file): StaticFile
    {
        $catalog = str_ends_with($file, '.js') ? Catalog::find(substr($file, 0, -strlen('.js'))) : null;
        abort_if($catalog === null, 404);

        return new StaticFile('text/javascript; charset=utf-8', $catalog->module());
    }
}
