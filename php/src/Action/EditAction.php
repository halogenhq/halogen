<?php

declare(strict_types=1);

namespace Halogen\Action;

use Closure;
use Illuminate\Database\Eloquent\Model;

/** Goes to a record's edit page, for the users whom the policy's `update` allows. */
final class EditAction extends BuiltinAction
{
    public private(set) ?Closure $write = null;

    /**
     * Writes what this button saves, in place of the `saveRecord()` of the resource or the manager. It takes the record with
     * its changes and the form's extra input by name. Only the modal of a relation manager or of a simple resource saves from
     * the button.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel, array<string, mixed>): mixed  $write
     */
    public function saveUsing(Closure $write): self
    {
        $this->write = $write;

        return $this;
    }

    /** @internal */
    public function builtin(): string
    {
        return 'edit';
    }
}
