<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Admin;

use Halogen\Renderer;
use Halogen\RendererBundle;

final class PlainRenderer implements Renderer
{
    public function bundle(): RendererBundle
    {
        return new RendererBundle('plain', dirname(__DIR__).'/renderer', 'src/pages', 'js', '@acme/plain', dirname(__DIR__).'/renderer/stubs', ['plain' => 'runtime/plain.js'], dirname(__DIR__).'/renderer/ssr.js', dirname(__DIR__).'/renderer/screen.html');
    }
}
