<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ExprCountGt extends WireObject implements Expr
{
    protected const array TAGS = ['op' => 'countGt'];

    public function __construct(
        public int $count,
        public string $field,
    ) {}
}
