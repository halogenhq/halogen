<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Expr;
use Halogen\Schema\Operation;

/** @internal */
trait TakesVisibility
{
    /** @internal */
    public private(set) Shown $shown {
        get => $this->shown ??= new Shown;
    }

    /** Hides it, with its fields, from a user whom the policy's method refuses. A write leaves those fields out. */
    public function visibleFor(string $ability): static
    {
        $this->shown->for($ability);

        return $this;
    }

    /** Hides it, with its fields, on those pages, whose writes leave the fields out. */
    public function hiddenOn(Operation ...$operations): static
    {
        $this->shown->hideOn(...$operations);

        return $this;
    }

    /** Shows it, with its fields, while the condition holds. While it's hidden, its fields submit nothing. */
    public function visibleWhen(Expr $condition): static
    {
        $this->shown->showWhen($condition);

        return $this;
    }

    /** Hides it, with its fields, while the condition holds. While it's hidden, its fields submit nothing. */
    public function hiddenWhen(Expr $condition): static
    {
        $this->shown->hideWhen($condition);

        return $this;
    }
}
