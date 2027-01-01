<?php

declare(strict_types=1);

namespace Halogen\Action;

use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Illuminate\Database\Eloquent\Model;

/**
 * An action in a form's section or callout, which reads and sets the form as the browser holds it. The save writes what it
 * sets.
 *
 * `handle()` runs in no transaction. A toast shows on the form's page, and a redirect leaves it. It names the type of the
 * input that the action's modal collects, and may leave it out. `$columns` names the form's fields, as in
 * `$state->set($columns->published, true)`.
 *
 * @template TModel of Model|Input
 * @template TInput of Input = NoInput
 *
 * @extends HasDefinition<TModel, TInput>
 *
 * @method ActionResult|null handle(FormState $state, Columns<TModel> $columns, TInput $input)
 */
abstract class FormAction extends HasDefinition
{
    /**
     * The method of the model's policy that says who may run it, of those who may save the form. One that takes a record
     * keeps it off the create page.
     */
    public function ability(): ?string
    {
        return null;
    }
}
