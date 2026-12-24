<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\Assistant\Assistant;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Wire\SectionFigures;
use Halogen\Tests\Fixtures\Wire\SectionFilters;
use Illuminate\Support\Facades\Gate;

/** The assistant's panel, whose editors share the screens that they save. */
abstract class ScreenTestCase extends ConversationTestCase
{
    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        Gate::define('share-screens', fn (Editor $user): bool => in_array($user->role, ['editor', 'chief'], true));
        Gate::define('read-figures', fn (Editor $user): bool => $user->role !== 'intern');
    }

    protected function assistant(): Assistant
    {
        return parent::assistant()->shareScreensFor('share-screens')->widget(SectionFigures::make()->visibleFor('read-figures'), SectionFilters::class);
    }
}
