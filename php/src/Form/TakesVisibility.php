<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Schema\Expr;
use Halogen\Schema\Operation;
use Illuminate\Database\Eloquent\Model;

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

    /**
     * Shows it, with its entries, on the records that the closure returns true for. An infolist's layout alone takes it.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): bool  $visible
     */
    public function visibleUsing(Closure $visible): static
    {
        $this->shown->if($visible);

        return $this;
    }

    /** Hides it, with its fields, on those pages, whose writes leave the fields out. */
    public function hiddenOn(Operation ...$operations): static
    {
        $this->shown->hideOn(...$operations);

        return $this;
    }

    /** Shows it, with its fields, while the condition holds, over the form's values or an infolist's record. While it's hidden, its fields submit nothing. */
    public function visibleWhen(Expr $condition): static
    {
        $this->shown->showWhen($condition);

        return $this;
    }

    /** Hides it, with its fields, while the condition holds, over the form's values or an infolist's record. While it's hidden, its fields submit nothing. */
    public function hiddenWhen(Expr $condition): static
    {
        $this->shown->hideWhen($condition);

        return $this;
    }
}
