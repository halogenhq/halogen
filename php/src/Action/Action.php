<?php

declare(strict_types=1);

namespace Halogen\Action;

use Illuminate\Database\Eloquent\Model;

/**
 * An action that runs on one record. The class names it on the wire: `PublishNow` is `publish-now`.
 *
 * `handle()` runs in a transaction, on the locked row. It names the types that it takes, and may leave out the input.
 *
 * @template TModel of Model
 * @template TInput of Input = NoInput
 *
 * @extends HasDefinition<TModel, TInput>
 *
 * @method ActionResult|null handle(TModel $record, TInput $input)
 */
abstract class Action extends HasDefinition
{
    use ReportsChanges;

    /** The method of the model's policy that says who may run the action. */
    abstract public function ability(): string;
}
