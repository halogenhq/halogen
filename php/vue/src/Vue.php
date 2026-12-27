<?php

declare(strict_types=1);

namespace Halogen\Vue;

use Halogen\Renderer;
use Halogen\RendererBundle;

final class Vue implements Renderer
{
    public function bundle(): RendererBundle
    {
        return new RendererBundle(
            id: 'vue',
            directory: dirname(__DIR__).'/dist',
            pages: 'src/pages',
            extension: 'vue',
            package: '@halogenhq/vue',
            stubs: dirname(__DIR__).'/stubs',
            sharedModules: [
                'vue' => 'runtime/vue.js',
                '@inertiajs/vue3' => 'runtime/inertia-vue3.js',
                '@halogenhq/vue' => 'runtime/halogen-vue.js',
            ],
            serverModule: dirname(__DIR__).'/ssr/ssr.js',
            screenDocument: dirname(__DIR__).'/mcp/screen.html',
        );
    }
}
