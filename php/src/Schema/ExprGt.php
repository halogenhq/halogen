<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ExprGt extends WireObject implements Expr
{
    protected const array TAGS = ['op' => 'gt'];

    public function __construct(
        public string $field,
        public Operand $than,
    ) {}
}
