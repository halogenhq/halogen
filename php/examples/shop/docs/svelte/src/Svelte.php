<?php

declare(strict_types=1);

namespace Acme\Svelte;

// #region extending/asset-modules/renderer-integration-1
use Halogen\Renderer;
use Halogen\RendererBundle;

final class Svelte implements Renderer
{
    public function bundle(): RendererBundle
    {
        return new RendererBundle(
            id: 'svelte',
            directory: dirname(__DIR__).'/dist',
            pages: 'src/pages',
            extension: 'svelte',
            package: 'svelte-halogen',
            stubs: dirname(__DIR__).'/stubs',
            sharedModules: [
                'svelte' => 'runtime/svelte.js',
                '@inertiajs/svelte' => 'runtime/inertia-svelte.js',
            ],
        );
    }
}
// #endregion extending/asset-modules/renderer-integration-1
