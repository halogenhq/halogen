<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;
use stdClass;

/**
 * Sends a test to the webhook, on or off, which is tried once.
 *
 * @extends Action<Endpoint>
 */
final class SendTest extends Action
{
    public function ability(): string
    {
        return 'sendTest';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Send test'))->icon(Icon::Send);
    }

    public function handle(Endpoint $webhook): ActionResult
    {
        $delivery = $webhook->deliver(Webhooks::TEST, Delivery::bodyOf(Webhooks::TEST, new stdClass));

        return AfterCommit::tell(fn () => $delivery->queue(1, isAsked: true), __('The test is on its way. Its answer shows below.'), __("The test wasn't queued. The log has the error."));
    }
}
