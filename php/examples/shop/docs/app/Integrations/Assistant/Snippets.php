<?php

declare(strict_types=1);

namespace Docs\Integrations\Assistant;

use App\Admin\Widgets\RevenuePerWeek;
use App\Models\User;
use Halogen\Assistant\Assistant;
use Halogen\Panel;
use Laravel\Ai\Ai;
use Laravel\Ai\Contracts\Providers\TextProvider;

final class Snippets
{
    public static function turnOn(Panel $panel): Panel
    {
        // #region integrations/assistant/turn-on
        return $panel->assistant(
            Assistant::make()
                ->provider('anthropic')
                ->description('Ask about the orders, the customers and the catalog.')
                ->suggestions('Which orders wait to ship?', 'Which products run low?')
                ->instructions('An order ships once it is paid. A product runs low under ten units in stock.'),
        );
        // #endregion integrations/assistant/turn-on
    }

    public static function visibleFor(): Assistant
    {
        // #region integrations/assistant/visible-for
        return Assistant::make()
            ->provider('anthropic')
            ->visibleFor('use-assistant');
        // #endregion integrations/assistant/visible-for
    }

    public static function suggestions(): Assistant
    {
        // #region integrations/assistant/suggestions-with
        return Assistant::make()
            ->provider('anthropic')
            ->suggestionsUsing(fn (User $user): array => $user->isAdmin()
                ? ['How did sales go this week?', 'Which products run low?']
                : ['Which orders wait to ship?', 'What did we ship today?']);
        // #endregion integrations/assistant/suggestions-with
    }

    public static function keyBindings(): Assistant
    {
        // #region integrations/assistant/key-bindings
        return Assistant::make()
            ->provider('anthropic')
            ->keyBindings('mod+i');
        // #endregion integrations/assistant/key-bindings
    }

    public static function limits(): Assistant
    {
        // #region integrations/assistant/limits
        return Assistant::make()
            ->provider('anthropic')
            ->rateLimit(5)
            ->dailyTokenBudget(200_000)
            ->maxSteps(6)
            ->retention(30);
        // #endregion integrations/assistant/limits
    }

    public static function eachUser(): Assistant
    {
        // #region integrations/assistant/providers-provider-for-each-user
        // The questions of the rest of the team stay on the store's own server.
        return Assistant::make()
            ->providerUsing(fn (User $user): TextProvider => Ai::textProvider($user->isAdmin() ? 'anthropic' : 'store'));
        // #endregion integrations/assistant/providers-provider-for-each-user
    }

    public static function screens(Panel $panel): Panel
    {
        // #region integrations/screens/assistant
        return $panel
            ->assistant(
                Assistant::make()
                    ->provider('anthropic')
                    ->shareScreensFor('share-screens')
                    ->widget(RevenuePerWeek::class),
            )
            ->screens();
        // #endregion integrations/screens/assistant
    }

    public static function limitedWidget(): Assistant
    {
        // #region integrations/screens/widget-with
        return Assistant::make()
            ->provider('anthropic')
            ->widget(RevenuePerWeek::make()->visibleFor('view-revenue'));
        // #endregion integrations/screens/widget-with
    }
}
