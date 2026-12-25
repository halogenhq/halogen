<?php

declare(strict_types=1);

namespace Halogen\Action;

use Illuminate\Database\Eloquent\Model;

/**
 * An action of a resource's header or toolbar that runs on no record, in no transaction.
 *
 * `handle()` names the type of the input, and may leave it out.
 *
 * @template TModel of Model
 * @template TInput of Input = NoInput
 *
 * @extends HasDefinition<TModel, TInput>
 *
 * @method ActionResult|null handle(TInput $input)
 */
abstract class ResourceAction extends HasDefinition
{
    /** The method of the model's policy that says who may run the action. */
    abstract public function ability(): string;
}
