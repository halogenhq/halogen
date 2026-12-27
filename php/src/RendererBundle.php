<?php

declare(strict_types=1);

namespace Halogen;

final readonly class RendererBundle
{
    // What every renderer's bundle has for the modules of a host to share, beside the renderer's own.
    private const array SHARED = [
        '@halogenhq/core' => 'runtime/halogen-core.js',
        '@halogenhq/core/registry' => 'runtime/halogen-core-registry.js',
        '@inertiajs/core' => 'runtime/inertia-core.js',
        '@tiptap/core' => 'runtime/tiptap-core.js',
    ];

    /**
     * @param  string  $id  A plain name, which the vendor directory `halogen-{id}` takes.
     * @param  string  $directory  The built bundle: `app.js`, `app.css`, `fonts.css`, Vite's `manifest.json` and `version.json`.
     * @param  string  $pages  Where the manifest's keys have the pages, such as `src/pages`.
     * @param  string  $extension  The extension of a page's file in those keys, and of a component that a generator writes.
     * @param  string  $package  Its npm package, which a host's own components import, and its `app.css` a compiled theme.
     * @param  string  $stubs  The directory of the generators' stubs: `component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`.
     * @param  array<string, string>  $sharedModules  The bundle's file for each bare specifier that a host's components share with the panel.
     * @param  string|null  $serverModule  The file that `ssr()` renders the pages with: one ES module that runs on Node with no other package, and exports `render(page)` and `serve()`.
     * @param  string|null  $screenDocument  The file that an AI client draws a screen with: one HTML document that loads nothing, whose `<script type="application/json">` takes the words of a locale.
     */
    public function __construct(
        public string $id,
        public string $directory,
        public string $pages,
        public string $extension,
        public string $package,
        public string $stubs,
        public array $sharedModules = [],
        public ?string $serverModule = null,
        public ?string $screenDocument = null,
    ) {}

    /**
     * The bare specifiers that a host's component shares with the panel, with the file that each resolves to.
     *
     * @internal
     *
     * @return array<string, string>
     */
    public function shared(): array
    {
        return [...self::SHARED, ...$this->sharedModules];
    }
}
