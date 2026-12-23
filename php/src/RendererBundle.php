<?php

declare(strict_types=1);

namespace Halogen;

final readonly class RendererBundle
{
    /**
     * @param  string  $id  A plain name, which the vendor directory `halogen-{id}` takes.
     * @param  string  $directory  The built bundle: `app.js`, `app.css`, `fonts.css`, Vite's `manifest.json` and `version.json`.
     * @param  string  $pages  Where the manifest's keys have the pages, such as `src/pages`.
     * @param  string  $extension  The extension of a page's file in those keys, and of a component that a generator writes.
     * @param  string  $package  Its npm package, which a host's own components import.
     * @param  string  $stubs  The directory of the generators' stubs: `component.field`, `component.column`, `component.entry`, `page.custom` and `extensions.vite.config`.
     * @param  array<string, string>  $sharedModules  The bundle's file for each bare specifier that a host's components share with the panel.
     */
    public function __construct(
        public string $id,
        public string $directory,
        public string $pages,
        public string $extension,
        public string $package,
        public string $stubs,
        public array $sharedModules = [],
    ) {}
}
