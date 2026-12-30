<?php

declare(strict_types=1);

namespace Tests\Samples;

use Docs\Quickstart\ProductResourceTest;

final class QuickstartResourceTest extends ProductResourceTest
{
    protected function setUp(): void
    {
        parent::setUp();
        Quickstart::start();
    }
}
