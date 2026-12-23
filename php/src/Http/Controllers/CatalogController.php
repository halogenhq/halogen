<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\StaticFile;
use Halogen\I18n\Catalogs;
use Halogen\Panels;

/** @internal */
final class CatalogController
{
    public function __invoke(Catalogs $catalogs, Panels $panels, string $file, string $panel): StaticFile
    {
        $catalog = str_ends_with($file, '.js') ? $catalogs->find($panels->get($panel), substr($file, 0, -strlen('.js'))) : null;
        abort_if($catalog === null, 404);

        return new StaticFile('text/javascript; charset=utf-8', $catalog->module());
    }
}
