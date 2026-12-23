<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\Assistant\Assistant;
use Halogen\Tests\Fixtures\Wire\AidePanelProvider;
use Laravel\Ai\AiServiceProvider;

/** The wire's panels, and one with an assistant. */
abstract class ConversationTestCase extends WireTestCase
{
    protected function getPackageProviders($app): array
    {
        AidePanelProvider::$assistant = $this->assistant();

        return [AiServiceProvider::class, ...parent::getPackageProviders($app), AidePanelProvider::class];
    }

    protected function assistant(): Assistant
    {
        return Assistant::make()->rateLimit(50);
    }
}
