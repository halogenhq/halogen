<?php

declare(strict_types=1);

namespace Docs\Actions;

use App\Mail\OrderConfirmation;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Mail;

/** @extends Action<Order> */
final class ResendConfirmation extends Action
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::MailCheck);
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        Mail::to($record->customer?->email)->queue(new OrderConfirmation($record));

        return ActionResult::success('Confirmation sent.');
    }
}
