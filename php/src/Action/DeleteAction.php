<?php

declare(strict_types=1);

namespace Halogen\Action;

/** Deletes a record, once the user confirms, where the policy's `delete` allows it. */
final class DeleteAction extends BuiltinAction
{
    public function builtin(): string
    {
        return 'delete';
    }
}
