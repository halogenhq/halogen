<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ExprLte extends Expression
{
    protected const array TAGS = ['op' => 'lte'];

    public function __construct(
        public string $field,
        public Operand $than,
    ) {}
}
