<?php

declare(strict_types=1);

namespace Halogen\React;

use Halogen\Renderer;
use Halogen\RendererBundle;

final class React implements Renderer
{
    public function bundle(): RendererBundle
    {
        return new RendererBundle(
            id: 'react',
            directory: dirname(__DIR__).'/dist',
            pages: 'src/pages',
            extension: 'tsx',
            package: '@halogenhq/react',
            stubs: dirname(__DIR__).'/stubs',
            sharedModules: [
                'react' => 'runtime/react.js',
                'react/jsx-runtime' => 'runtime/react-jsx-runtime.js',
                'react-dom' => 'runtime/react-dom.js',
                '@inertiajs/react' => 'runtime/inertia-react.js',
                '@halogenhq/react' => 'runtime/halogen-react.js',
            ],
            serverModule: dirname(__DIR__).'/ssr/ssr.js',
            screenDocument: dirname(__DIR__).'/mcp/screen.html',
        );
    }
}
