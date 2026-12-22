<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ExprAnd extends WireObject implements Expr
{
    protected const array TAGS = ['op' => 'and'];

    /** @param  list<Expr>  $exprs */
    public function __construct(
        public array $exprs,
    ) {}
}
