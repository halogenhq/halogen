<?php

declare(strict_types=1);

namespace Halogen\Svelte;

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
            package: '@halogenhq/svelte',
            stubs: dirname(__DIR__).'/stubs',
            sharedModules: [
                'svelte' => 'runtime/svelte.js',
                'svelte/animate' => 'runtime/svelte-animate.js',
                'svelte/attachments' => 'runtime/svelte-attachments.js',
                'svelte/easing' => 'runtime/svelte-easing.js',
                'svelte/events' => 'runtime/svelte-events.js',
                'svelte/internal/client' => 'runtime/svelte-internal-client.js',
                'svelte/internal/disclose-version' => 'runtime/svelte-internal-disclose-version.js',
                'svelte/internal/flags/async' => 'runtime/svelte-internal-flags-async.js',
                'svelte/internal/flags/custom-renderer' => 'runtime/svelte-internal-flags-custom-renderer.js',
                'svelte/internal/flags/legacy' => 'runtime/svelte-internal-flags-legacy.js',
                'svelte/internal/flags/tracing' => 'runtime/svelte-internal-flags-tracing.js',
                'svelte/internal/init-operations' => 'runtime/svelte-internal-init-operations.js',
                'svelte/legacy' => 'runtime/svelte-legacy.js',
                'svelte/motion' => 'runtime/svelte-motion.js',
                'svelte/reactivity' => 'runtime/svelte-reactivity.js',
                'svelte/reactivity/window' => 'runtime/svelte-reactivity-window.js',
                'svelte/store' => 'runtime/svelte-store.js',
                'svelte/transition' => 'runtime/svelte-transition.js',
                '@inertiajs/svelte' => 'runtime/inertia-svelte.js',
                '@halogenhq/svelte' => 'runtime/halogen-svelte.js',
            ],
            serverModule: dirname(__DIR__).'/ssr/ssr.js',
            screenDocument: dirname(__DIR__).'/mcp/screen.html',
        );
    }
}
