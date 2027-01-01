<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Notification;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;

/**
 * Shows the secret that signs what is sent, in the toast, since a modal's values load before the user confirms the password.
 *
 * @extends Action<Endpoint>
 */
final class ShowSecret extends Action
{
    public function ability(): string
    {
        return 'showSecret';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Show secret'))->icon(Icon::Key)->requiresPasswordConfirmation();
    }

    public function handle(Endpoint $webhook): ActionResult
    {
        return self::show($webhook);
    }

    public static function show(Endpoint $webhook): ActionResult
    {
        return ActionResult::notify(
            Notification::make(__('The secret of :name', ['name' => $webhook->name]))->status(Status::Info)->body($webhook->secret)->persistent(),
        );
    }
}
