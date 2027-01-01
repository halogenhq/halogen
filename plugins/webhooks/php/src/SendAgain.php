<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;

/**
 * Sends a delivery again, with the same body and the same ID.
 *
 * @extends Action<Delivery>
 */
final class SendAgain extends Action
{
    public function __construct(private readonly Webhooks $plugin) {}

    public function ability(): string
    {
        return 'sendAgain';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Send again'))
            ->icon(Icon::RotateCcw)
            ->requiresConfirmation()
            ->modalDescription(__('The body and the ID stay the same, so the receiver can tell that it has seen it.'));
    }

    public function handle(Delivery $delivery): ActionResult
    {
        $delivery->update(['status' => DeliveryStatus::Pending, 'finished_at' => null]);

        return AfterCommit::tell(fn () => $delivery->queue($this->plugin->tries), __('It is on its way again.'), __("It wasn't queued. The log has the error."));
    }
}
