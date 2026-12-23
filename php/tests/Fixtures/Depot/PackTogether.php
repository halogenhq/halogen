<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Depot;

use Halogen\Action\ActionResult;
use Halogen\Action\BulkCollectionAction;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Illuminate\Database\Eloquent\Collection;

/** @extends BulkCollectionAction<Order, PackInput> */
final class PackTogether extends BulkCollectionAction
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->queue('packing')->timeout(80)->schema(PackInput::class, fn (Columns $input): array => [
            TextInput::make($input->note)->required(),
        ]);
    }

    public function handle(Collection $records, Input $input): ActionResult
    {
        $records->each(fn (Order $order) => $order->forceFill(['status' => OrderStatus::Sent])->save());

        return ActionResult::success("{$records->count()} in one box: {$input->note}.");
    }
}
