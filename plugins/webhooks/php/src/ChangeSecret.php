<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;
use Illuminate\Support\Str;

/**
 * Gives the webhook another secret and shows it.
 *
 * @extends Action<Endpoint>
 */
final class ChangeSecret extends Action
{
    public function ability(): string
    {
        return 'changeSecret';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Change secret'))
            ->icon(Icon::RefreshCw)
            ->destructive()
            ->requiresConfirmation()
            ->requiresPasswordConfirmation()
            ->modalDescription(__('The receiver refuses what is sent until it has the secret that you get here.'));
    }

    public function handle(Endpoint $webhook): ActionResult
    {
        $webhook->update(['secret' => self::newSecret()]);

        return ShowSecret::show($webhook);
    }

    public static function newSecret(): string
    {
        return Str::random(40);
    }
}
