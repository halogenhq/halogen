<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Depot;

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\ResourceAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;

/** @extends ResourceAction<Order, PackInput> */
final class CountStock extends ResourceAction
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'create';
    }

    public function definition(Definition $action): Definition
    {
        return $action->queued()->withoutOverlapping()->schema(PackInput::class, fn (Columns $input): array => [
            TextInput::make($input->note)->required(),
        ]);
    }

    public function handle(Input $input): ?ActionResult
    {
        Order::query()->update(['note' => $input->note]);

        return null;
    }
}
