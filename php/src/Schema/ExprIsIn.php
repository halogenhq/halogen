<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ExprIsIn extends Expression
{
    protected const array TAGS = ['op' => 'isIn'];

    /** @param  list<mixed>  $values */
    public function __construct(
        public string $field,
        public array $values,
    ) {}
}
