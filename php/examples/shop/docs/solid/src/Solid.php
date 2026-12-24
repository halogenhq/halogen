<?php

declare(strict_types=1);

namespace Acme\Solid;

// #region extending/asset-modules/renderer-integration-1
use Halogen\Renderer;
use Halogen\RendererBundle;

final class Solid implements Renderer
{
    public function bundle(): RendererBundle
    {
        return new RendererBundle(
            id: 'solid',
            directory: dirname(__DIR__).'/dist',
            pages: 'src/pages',
            extension: 'tsx',
            package: 'solid-halogen',
            stubs: dirname(__DIR__).'/stubs',
            sharedModules: [
                'solid-js' => 'runtime/solid.js',
                'inertia-adapter-solid' => 'runtime/inertia-solid.js',
            ],
        );
    }
}
// #endregion extending/asset-modules/renderer-integration-1
