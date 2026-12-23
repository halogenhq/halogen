<?php

declare(strict_types=1);

namespace Halogen\Action;

/** Goes to a record's edit page, for the users whom the policy's `update` allows. */
final class EditAction extends BuiltinAction
{
    public function builtin(): string
    {
        return 'edit';
    }
}
