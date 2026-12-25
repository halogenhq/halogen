<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** A condition that the browser and the server evaluate alike, such as `field($post->status)->eq(Status::Draft)`. */
interface Expr
{
    /** Holds while both do. */
    public function and(Expr $other): Expr;

    /** Holds while either does. */
    public function or(Expr $other): Expr;

    /** Holds while this one doesn't. */
    public function not(): Expr;
}
