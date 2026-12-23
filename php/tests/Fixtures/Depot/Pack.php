<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Depot;

use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Fail;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Illuminate\Database\Eloquent\Model;
use RuntimeException;

/** @extends BulkAction<Order, PackInput> */
final class Pack extends BulkAction
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->queued()->visibleUsing(fn (Order $order): bool => $order->status === OrderStatus::Open)->schema(PackInput::class, fn (Columns $input): array => [
            TextInput::make($input->note)->required(),
            TextInput::make($input->password)->password()->currentPassword(),
        ]);
    }

    public function handle(Model $record, Input $input): void
    {
        $record->forceFill(['status' => OrderStatus::Sent, 'note' => $input->note])->save();
        match ($record->note === 'break' ? $record->reference : '') {
            'F-2' => throw new Fail('The box is broken.'),
            'F-3' => throw new RuntimeException('secret'),
            default => null,
        };
    }
}
