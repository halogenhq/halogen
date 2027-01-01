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
        $catalog = $catalogs->of($panels->get($panel), basename($file, '.js'));
        abort_if($file !== "{$catalog->locale}.js", 404);

        return new StaticFile('text/javascript; charset=utf-8', $catalog->module());
    }
}
