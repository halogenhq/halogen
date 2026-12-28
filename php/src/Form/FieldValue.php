<?php

declare(strict_types=1);

namespace Halogen\Form;

use DateTimeInterface;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ModelCast;
use Halogen\Schema\Expr;
use Halogen\Schema\ExprContains;
use Halogen\Schema\ExprCountGt;
use Halogen\Schema\ExprEq;
use Halogen\Schema\ExprFilled;
use Halogen\Schema\ExprGt;
use Halogen\Schema\ExprGte;
use Halogen\Schema\ExprIsIn;
use Halogen\Schema\ExprIsTrue;
use Halogen\Schema\ExprLt;
use Halogen\Schema\ExprLte;
use Halogen\Schema\ExprStartsWith;
use Halogen\Schema\Operand;
use Halogen\Schema\OperandField;
use Halogen\Schema\OperandValue;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Date;

use function Illuminate\Support\enum_value;

/** A field that submits nothing, because it's hidden or disabled, reads as null. */
final readonly class FieldValue
{
    /** @internal What a name starts with for each form out. */
    public const string OUTER = '../';

    /**
     * @internal
     *
     * @param  Column<Model|Input, mixed>  $column
     */
    public function __construct(private Column $column, private string $around = '') {}

    /** The field of the form one further out. */
    public function outer(): self
    {
        return new self($this->column, self::OUTER.$this->around);
    }

    /** @internal */
    public function name(): string
    {
        return $this->around.$this->column->name();
    }

    public function isTrue(): Expr
    {
        return new ExprIsTrue($this->name());
    }

    public function eq(mixed $value): Expr
    {
        return new ExprEq($this->name(), $this->toWire($value));
    }

    /** @param list<mixed> $values For a list, whether one of its items is among them. */
    public function isIn(array $values): Expr
    {
        return new ExprIsIn($this->name(), array_map($this->toWire(...), $values));
    }

    public function filled(): Expr
    {
        return new ExprFilled($this->name());
    }

    public function blank(): Expr
    {
        return $this->filled()->not();
    }

    /** Compares a number or a date, with a value or with another `field()`. */
    public function gt(int|float|string|DateTimeInterface|self $than): Expr
    {
        return new ExprGt($this->name(), $this->operand($than));
    }

    public function gte(int|float|string|DateTimeInterface|self $than): Expr
    {
        return new ExprGte($this->name(), $this->operand($than));
    }

    public function lt(int|float|string|DateTimeInterface|self $than): Expr
    {
        return new ExprLt($this->name(), $this->operand($than));
    }

    public function lte(int|float|string|DateTimeInterface|self $than): Expr
    {
        return new ExprLte($this->name(), $this->operand($than));
    }

    /** Whether the text holds another, in the same case. */
    public function contains(string $text): Expr
    {
        return new ExprContains($this->name(), $text);
    }

    public function startsWith(string $prefix): Expr
    {
        return new ExprStartsWith($this->name(), $prefix);
    }

    /** Whether the list has more items than this. */
    public function countGt(int $count): Expr
    {
        return new ExprCountGt($count, $this->name());
    }

    private function operand(int|float|string|DateTimeInterface|self $than): Operand
    {
        return $than instanceof self ? new OperandField($than->name()) : new OperandValue($this->toWire($than));
    }

    private function toWire(mixed $value): mixed
    {
        return match (true) {
            ! $value instanceof DateTimeInterface => enum_value($value),
            // A date alone has no time zone to shift it to.
            ModelCast::isDay(ModelCast::of($this->column->holder(), $this->column->name())) => $value->format('Y-m-d'),
            default => Date::instance($value)->utc()->format('Y-m-d\TH:i:s\Z'),
        };
    }
}
