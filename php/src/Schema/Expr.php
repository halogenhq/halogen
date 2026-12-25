<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
interface Expr
{
    /** Holds while both do. */
    public function and(Expr $other): Expr;

    /** Holds while either does. */
    public function or(Expr $other): Expr;

    /** Holds while this one doesn't. */
    public function not(): Expr;
}
