<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Orchestra\Testbench\TestCase as Testbench;

abstract class TestCase extends Testbench
{
    use RefreshesDatabase;

    protected function migrations(): array
    {
        return [__DIR__.'/Fixtures/database/migrations', dirname(__DIR__).'/database/migrations'];
    }
}
