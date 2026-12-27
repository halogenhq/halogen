<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\Assistant\Assistant;
use Illuminate\Support\Facades\Gate;
use Laravel\Ai\AiServiceProvider;

/** The bureau with an assistant, which people ask in the discussion of a dispatch. */
abstract class AskingTestCase extends BureauTestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        Gate::define('ask-wire', fn (): bool => true);
    }

    protected function getPackageProviders($app): array
    {
        return [AiServiceProvider::class, ...parent::getPackageProviders($app)];
    }

    protected function migrations(): array
    {
        return [...parent::migrations(), dirname(__DIR__).'/database/ai'];
    }

    protected function assistant(): Assistant
    {
        return Assistant::make()->rateLimit(5)->dailyTokenBudget(1_000)->instructions('Write as the desk does.')->visibleFor('ask-wire');
    }
}
