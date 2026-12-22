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
        );
    }
}
