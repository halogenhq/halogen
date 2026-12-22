<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ExprIsIn extends WireObject implements Expr
{
    protected const array TAGS = ['op' => 'isIn'];

    /** @param  list<mixed>  $values */
    public function __construct(
        public string $field,
        public array $values,
    ) {}
}
