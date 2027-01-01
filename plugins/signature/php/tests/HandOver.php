<?php

declare(strict_types=1);

namespace Halogen\Signature\Tests;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\Toggle;
use Illuminate\Support\Facades\DB;
use Illuminate\Validation\ValidationException;

/** @extends Action<Delivery, HandOverInput> */
final class HandOver extends Action
{
    public function ability(): string
    {
        return 'handOver';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(HandOverInput::class, fn (Columns $input): array => [
            Receipt::signature()->input($input->receipt)->required(),
            Toggle::make($input->late),
        ]);
    }

    public function handle(Delivery $delivery, HandOverInput $input): ActionResult
    {
        $delivery->update(['title' => 'At the door']);
        DB::transaction(function () use ($delivery, $input): void {
            Receipt::signature()->sign($delivery, $input->receipt);
            if ($input->late) {
                throw ValidationException::withMessages(['late' => 'The round is over.']);
            }
        });

        return ActionResult::success('Handed over.');
    }
}
