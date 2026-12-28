<?php

declare(strict_types=1);

namespace Halogen\React\Tests;

use Halogen\React\React;
use Halogen\Tests\RendererTestCase;

final class ReactTest extends RendererTestCase
{
    protected static function renderer(): string
    {
        return React::class;
    }
}
