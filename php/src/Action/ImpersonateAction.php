<?php

declare(strict_types=1);

namespace Halogen\Action;

/**
 * Opens the panel as the user of the row, in a panel with `impersonation()` and on the resource of its users. It shows to
 * those whose `canImpersonate()` allows it, on the users whose `canBeImpersonated()` does and whom the panel lets in.
 */
final class ImpersonateAction extends BuiltinAction
{
    /** @internal */
    public function builtin(): string
    {
        return 'impersonate';
    }
}
