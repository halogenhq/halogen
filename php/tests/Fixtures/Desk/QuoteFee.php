<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\FormAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Halogen\Form\TextInput;
use Halogen\Tests\Fixtures\Models\Post;

/** @extends FormAction<Post, QuoteFeeInput> */
final class QuoteFee extends FormAction
{
    public function definition(Definition $action): Definition
    {
        return $action->schema(QuoteFeeInput::class, fn (Columns $input): array => [
            TextInput::make($input->hours)->integer()->required()->minValue(1),
        ]);
    }

    /** @param Columns<Post> $columns */
    public function handle(FormState $state, Columns $columns, QuoteFeeInput $input): ActionResult
    {
        $state->set($columns->fee, number_format($input->hours * 40, 2, '.', ''));

        return ActionResult::success("Quoted {$input->hours} hours");
    }
}
