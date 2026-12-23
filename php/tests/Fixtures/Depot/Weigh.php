<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Depot;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Fail;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Illuminate\Database\Eloquent\Model;
use RuntimeException;

/** @extends Action<Order, PackInput> */
final class Weigh extends Action
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->queued()->requiresVersion()->schema(PackInput::class, fn (Columns $input): array => [
            TextInput::make($input->note)->required(),
        ]);
    }

    public function handle(Model $record, Input $input): ?ActionResult
    {
        $record->forceFill(['note' => $input->note])->save();

        return match ($input->note) {
            'fail' => throw new Fail('The scale is off.'),
            'break' => throw new RuntimeException('secret'),
            'quiet' => null,
            default => ActionResult::success("Weighed {$record->reference}."),
        };
    }
}
