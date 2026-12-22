<?php

declare(strict_types=1);

namespace Halogen;

final readonly class RendererBundle
{
    /**
     * @param  string  $id  A plain name, which the vendor directory `halogen-{id}` takes.
     * @param  string  $directory  The built bundle: `app.js`, `app.css`, `fonts.css`, Vite's `manifest.json` and `version.json`.
     * @param  string  $pages  Where the manifest's keys have the pages, such as `src/pages`.
     * @param  string  $extension  The extension of a page's file in those keys.
     */
    public function __construct(
        public string $id,
        public string $directory,
        public string $pages,
        public string $extension,
    ) {}
}
