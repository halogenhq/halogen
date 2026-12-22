<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ExprGte extends WireObject implements Expr
{
    protected const array TAGS = ['op' => 'gte'];

    public function __construct(
        public string $field,
        public Operand $than,
    ) {}
}
