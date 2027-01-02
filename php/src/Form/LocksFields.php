<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Expr;

/** @internal */
trait LocksFields
{
    /** Lets only the users whom the policy's method allows change its fields, each of which may ask for a method of its own too. The others see them disabled, and a write leaves them out. */
    public function editableFor(string $ability): static
    {
        $this->shown->editableFor($ability);

        return $this;
    }

    /** Disables its fields while the condition holds, or their own do. A disabled field submits nothing. */
    public function disabledWhen(Expr $condition): static
    {
        $this->shown->disableWhen($condition);

        return $this;
    }
}
