<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Admin;

use Halogen\Renderer;
use Halogen\RendererBundle;

final class Unbuilt implements Renderer
{
    public function bundle(): RendererBundle
    {
        return new RendererBundle('un built', dirname(__DIR__).'/unbuilt', 'src/pages', 'js', '@acme/unbuilt', dirname(__DIR__).'/unbuilt/stubs', serverModule: dirname(__DIR__).'/unbuilt/ssr.js');
    }
}
