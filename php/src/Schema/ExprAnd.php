<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ExprAnd extends Expression
{
    protected const array TAGS = ['op' => 'and'];

    /** @param  list<Expr>  $exprs */
    public function __construct(
        public array $exprs,
    ) {}
}
