<?php

declare(strict_types=1);

namespace Halogen\Action;

use Illuminate\Database\Eloquent\Model;

/**
 * An action that runs on one record. The class names it on the wire: `PublishNow` is `publish-now`.
 *
 * @template TModel of Model
 * @template TInput of Input = NoInput
 *
 * @extends HasDefinition<TModel, TInput>
 */
abstract class Action extends HasDefinition
{
    use ReportsChanges;

    /** The method of the model's policy that says who may run the action. */
    abstract public function ability(): string;

    /**
     * Runs in a transaction, on the locked row.
     *
     * @param  TModel  $record
     * @param  TInput  $input
     */
    abstract public function handle(Model $record, Input $input): ?ActionResult;
}
