<?php

declare(strict_types=1);

namespace Halogen\Action;

use Closure;
use Illuminate\Database\Eloquent\Model;

/** Creates a related record of the owner's in a modal, for the users whom the related policy's `create` allows. */
final class CreateAction extends BuiltinAction
{
    public private(set) ?Closure $write = null;

    /**
     * Writes what this button creates, in place of the manager's `createRecord()`. It takes the filled record and the
     * form's extra input by name, and returns the one that it saved.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel, array<string, mixed>): TModel  $write
     */
    public function createUsing(Closure $write): self
    {
        $this->write = $write;

        return $this;
    }

    /** @internal */
    public function kind(): ActionKind
    {
        return ActionKind::Resource;
    }

    /** @internal */
    public function builtin(): string
    {
        return 'create';
    }
}
