<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ExprLt extends Expression
{
    protected const array TAGS = ['op' => 'lt'];

    public function __construct(
        public string $field,
        public Operand $than,
    ) {}
}
