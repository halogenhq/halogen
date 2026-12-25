<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ExprCountGt extends Expression
{
    protected const array TAGS = ['op' => 'countGt'];

    public function __construct(
        public int $count,
        public string $field,
    ) {}
}
