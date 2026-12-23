<?php

declare(strict_types=1);

namespace Halogen\Action;

use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Illuminate\Database\Eloquent\Model;

/**
 * An action in a form's section or callout, which reads and sets the form as the browser holds it. The save writes what it
 * sets, and its confirmation is all the modal that it has.
 *
 * @template TModel of Model|Input
 *
 * @extends HasDefinition<TModel, NoInput>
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

    /**
     * Runs in no transaction. A toast shows on the form's page, and a redirect leaves it.
     *
     * @param  Columns<TModel>  $columns  Name the fields, as in `$state->set($columns->published, true)`.
     */
    abstract public function handle(FormState $state, Columns $columns): ?ActionResult;
}
