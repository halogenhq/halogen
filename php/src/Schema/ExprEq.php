<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ExprEq extends WireObject implements Expr
{
    protected const array TAGS = ['op' => 'eq'];

    public function __construct(
        public string $field,
        public mixed $value,
    ) {}
}
