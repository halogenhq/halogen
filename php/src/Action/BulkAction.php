<?php

declare(strict_types=1);

namespace Halogen\Action;

use Illuminate\Database\Eloquent\Model;

/**
 * An action that runs on each selected record that its policy allows, in a transaction of its own.
 *
 * @template TModel of Model
 * @template TInput of Input = NoInput
 *
 * @extends HasDefinition<TModel, TInput>
 */
abstract class BulkAction extends HasDefinition
{
    /**
     * `Skip` and `Fail` leave the record as it was.
     *
     * @param  TModel  $record
     * @param  TInput  $input
     */
    abstract public function handle(Model $record, Input $input): void;
}
