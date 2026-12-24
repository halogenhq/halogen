<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Laravel\Ai\AiServiceProvider;

abstract class AssistantTestCase extends PanelTestCase
{
    protected function getPackageProviders($app): array
    {
        return [AiServiceProvider::class, ...parent::getPackageProviders($app)];
    }
}
