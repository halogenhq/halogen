<?php

declare(strict_types=1);

namespace Halogen\Vue\Tests;

use Halogen\Tests\RendererTestCase;
use Halogen\Vue\Vue;

final class VueTest extends RendererTestCase
{
    protected static function renderer(): string
    {
        return Vue::class;
    }
}
