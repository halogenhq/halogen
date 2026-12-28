<?php

declare(strict_types=1);

namespace Halogen\Action;

use Closure;
use Illuminate\Database\Eloquent\Model;

/** Deletes a record, once the user confirms, where the policy's `delete` allows it. */
final class DeleteAction extends BuiltinAction
{
    public private(set) ?Closure $write = null;

    /**
     * Writes what this button does, in place of the `deleteRecord()` of the resource or the manager. False refuses the
     * delete.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): bool  $write
     */
    public function deleteUsing(Closure $write): self
    {
        $this->write = $write;

        return $this;
    }

    /** @internal */
    public function builtin(): string
    {
        return 'delete';
    }
}
