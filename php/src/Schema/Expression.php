<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
abstract readonly class Expression extends WireObject implements Expr
{
    public function and(Expr $other): Expr
    {
        return new ExprAnd([...($this instanceof ExprAnd ? $this->exprs : [$this]), ...($other instanceof ExprAnd ? $other->exprs : [$other])]);
    }

    public function or(Expr $other): Expr
    {
        return new ExprOr([...($this instanceof ExprOr ? $this->exprs : [$this]), ...($other instanceof ExprOr ? $other->exprs : [$other])]);
    }

    public function not(): Expr
    {
        return $this instanceof ExprNot ? $this->expr : new ExprNot($this);
    }
}
