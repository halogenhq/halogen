<?php

declare(strict_types=1);

namespace Docs\Results;

// #region actions/results-and-undo/reveal
use App\Models\Customer;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\RevealedValues;

/** @extends Action<Customer> */
final class RotateApiKey extends Action
{
    public function __construct(private readonly ApiKeys $keys) {}

    public function definition(Definition $action): Definition
    {
        return $action->label('Rotate API key')->requiresConfirmation()->reveals();
    }

    public function ability(): string
    {
        return 'update';
    }

    public function handle(Customer $customer): ActionResult
    {
        $key = $this->keys->rotate($customer);

        return ActionResult::reveal(
            RevealedValues::make('API key rotated')
                ->description('Copy the key now. The old one stopped working.')
                ->value('Key ID', $key->id)
                ->value('API key', $key->secret),
        );
    }
}
// #endregion actions/results-and-undo/reveal
