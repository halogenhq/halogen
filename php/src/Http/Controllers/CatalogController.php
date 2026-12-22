<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\Catalog;
use Halogen\Http\StaticFile;

/** @internal */
final class CatalogController
{
    public function __invoke(string $locale): StaticFile
    {
        $catalog = Catalog::find($locale) ?? abort(404);

        return new StaticFile('text/javascript; charset=utf-8', $catalog->module());
    }
}
