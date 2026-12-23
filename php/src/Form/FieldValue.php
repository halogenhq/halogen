<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Expr;
use Halogen\Schema\ExprEq;
use Halogen\Schema\ExprFilled;
use Halogen\Schema\ExprIsIn;
use Halogen\Schema\ExprIsTrue;
use Halogen\Schema\ExprNot;

use function Illuminate\Support\enum_value;

/** A field that submits nothing, because it's hidden or disabled, reads as null. */
final readonly class FieldValue
{
    /** @internal */
    public function __construct(private string $field) {}

    public function isTrue(): Expr
    {
        return new ExprIsTrue($this->field);
    }

    public function eq(mixed $value): Expr
    {
        return new ExprEq($this->field, enum_value($value));
    }

    /** @param list<mixed> $values */
    public function isIn(array $values): Expr
    {
        return new ExprIsIn($this->field, array_map(fn (mixed $value): mixed => enum_value($value), $values));
    }

    public function filled(): Expr
    {
        return new ExprFilled($this->field);
    }

    public function blank(): Expr
    {
        return new ExprNot($this->filled());
    }
}
