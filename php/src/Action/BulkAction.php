<?php

declare(strict_types=1);

namespace Halogen\Action;

use Illuminate\Database\Eloquent\Model;

/**
 * An action that runs on each selected record that its policy allows, in a transaction of its own.
 *
 * `handle()` names the types that it takes, and may leave out the input. `Skip` and `Fail` leave the record as it was.
 *
 * @template TModel of Model
 * @template TInput of Input = NoInput
 *
 * @extends HasDefinition<TModel, TInput>
 *
 * @method void handle(TModel $record, TInput $input)
 */
abstract class BulkAction extends HasDefinition
{
    use ReportsChanges;

    /** The method of the model's policy that says who may run the action. */
    abstract public function ability(): string;
}
