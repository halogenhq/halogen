<?php

declare(strict_types=1);

namespace Halogen\Action;

use Illuminate\Database\Eloquent\Model;

/**
 * An action of a resource's header or toolbar that runs on no record, in no transaction.
 *
 * @template TModel of Model
 * @template TInput of Input = NoInput
 *
 * @extends HasDefinition<TModel, TInput>
 */
abstract class ResourceAction extends HasDefinition
{
    /** The method of the model's policy that says who may run the action. */
    abstract public function ability(): string;

    /**
     * @param  TInput  $input
     */
    abstract public function handle(Input $input): ?ActionResult;
}
