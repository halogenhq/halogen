<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ExprOr extends Expression
{
    protected const array TAGS = ['op' => 'or'];

    /** @param  list<Expr>  $exprs */
    public function __construct(
        public array $exprs,
    ) {}
}
