<?php

declare(strict_types=1);

namespace Halogen\Action;

use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;

/**
 * An action that runs once on the selected records that its policy allows, in one transaction.
 *
 * @template TModel of Model
 * @template TInput of Input = NoInput
 *
 * @extends HasDefinition<TModel, TInput>
 */
abstract class BulkCollectionAction extends HasDefinition
{
    /** The method of the model's policy that says who may run the action. */
    abstract public function ability(): string;

    /**
     * @param  Collection<int, TModel>  $records  The locked rows.
     * @param  TInput  $input
     */
    abstract public function handle(Collection $records, Input $input): ?ActionResult;
}
