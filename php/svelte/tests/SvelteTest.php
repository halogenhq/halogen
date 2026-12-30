<?php

declare(strict_types=1);

namespace Halogen\Svelte\Tests;

use Halogen\Svelte\Svelte;
use Halogen\Tests\RendererTestCase;

final class SvelteTest extends RendererTestCase
{
    protected static function renderer(): string
    {
        return Svelte::class;
    }
}
