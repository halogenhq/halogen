<?php

declare(strict_types=1);

namespace Halogen\Action;

use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;

/**
 * An action that runs once on the selected records that its policy allows, in one transaction.
 *
 * `handle()` takes the locked rows. It names the type of the input, and may leave it out.
 *
 * @template TModel of Model
 * @template TInput of Input = NoInput
 *
 * @extends HasDefinition<TModel, TInput>
 *
 * @method ActionResult|null handle(Collection<int, TModel> $records, TInput $input)
 */
abstract class BulkCollectionAction extends HasDefinition
{
    /** The method of the model's policy that says who may run the action. */
    abstract public function ability(): string;
}
