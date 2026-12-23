<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Expr;
use Halogen\Schema\ExprAnd;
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
use Halogen\Schema\ExprNot;
use Halogen\Schema\ExprOr;
use Halogen\Schema\ExprStartsWith;
use Halogen\Schema\Operand;
use Halogen\Schema\OperandField;
use Halogen\Schema\OperandValue;
use InvalidArgumentException;
use stdClass;

/**
 * Evaluates an expression as the browser does.
 *
 * @internal
 */
final class Condition
{
    private const string MOMENT = '/^(\d{4}-\d{2}-\d{2})(?:T(\d{2}:\d{2})(?::(\d{2})(?:\.(\d{1,9}))?)?Z?)?$/D';

    public static function holds(Expr $condition, FormValues $values): bool
    {
        return match (true) {
            $condition instanceof ExprIsTrue => $values->get($condition->field) === true,
            $condition instanceof ExprEq => self::equals($values->get($condition->field), $condition->value),
            $condition instanceof ExprIsIn => self::isIn($values->get($condition->field), $condition->values),
            $condition instanceof ExprFilled => self::isFilled($values->get($condition->field)),
            $condition instanceof ExprGt => self::compare($values, $condition->field, $condition->than) === 1,
            $condition instanceof ExprGte => in_array(self::compare($values, $condition->field, $condition->than), [0, 1], true),
            $condition instanceof ExprLt => self::compare($values, $condition->field, $condition->than) === -1,
            $condition instanceof ExprLte => in_array(self::compare($values, $condition->field, $condition->than), [-1, 0], true),
            $condition instanceof ExprContains => is_string($text = $values->get($condition->field)) && str_contains($text, $condition->value),
            $condition instanceof ExprStartsWith => is_string($text = $values->get($condition->field)) && str_starts_with($text, $condition->value),
            $condition instanceof ExprCountGt => self::count($values->get($condition->field)) > $condition->count,
            $condition instanceof ExprAnd => array_all($condition->exprs, fn (Expr $expr): bool => self::holds($expr, $values)),
            $condition instanceof ExprOr => array_any($condition->exprs, fn (Expr $expr): bool => self::holds($expr, $values)),
            $condition instanceof ExprNot => ! self::holds($condition->expr, $values),
            default => throw new InvalidArgumentException($condition::class.' is no expression of the contract.'),
        };
    }

    /** @return list<string> The fields that it reads. */
    public static function fields(Expr $condition): array
    {
        return match (true) {
            $condition instanceof ExprAnd, $condition instanceof ExprOr => array_merge([], ...array_map(self::fields(...), $condition->exprs)),
            $condition instanceof ExprNot => self::fields($condition->expr),
            $condition instanceof ExprGt, $condition instanceof ExprGte, $condition instanceof ExprLt, $condition instanceof ExprLte => $condition->than instanceof OperandField
                ? [$condition->field, $condition->than->field]
                : [$condition->field],
            $condition instanceof ExprIsTrue, $condition instanceof ExprEq, $condition instanceof ExprIsIn, $condition instanceof ExprFilled,
            $condition instanceof ExprContains, $condition instanceof ExprStartsWith, $condition instanceof ExprCountGt => [$condition->field],
            default => throw new InvalidArgumentException($condition::class.' is no expression of the contract.'),
        };
    }

    public static function equals(mixed $a, mixed $b): bool
    {
        [$a, $b] = [$a instanceof stdClass ? (array) $a : $a, $b instanceof stdClass ? (array) $b : $b];
        if (is_array($a) && is_array($b)) {
            return count($a) === count($b)
                && array_is_list($a) === array_is_list($b)
                && array_all($a, fn (mixed $item, int|string $key): bool => array_key_exists($key, $b) && self::equals($item, $b[$key]));
        }
        // Two texts are the same only as they are written, so `2` isn't `2.0`.
        if (is_string($a) && is_string($b)) {
            return $a === $b;
        }
        $number = self::number($a);

        return $number === null ? $a === $b : $number === self::number($b);
    }

    /** @param list<mixed> $values */
    private static function isIn(mixed $value, array $values): bool
    {
        $items = is_array($value) && array_is_list($value) ? $value : [$value];

        return array_any($items, fn (mixed $item): bool => array_any($values, fn (mixed $listed): bool => self::equals($item, $listed)));
    }

    private static function isFilled(mixed $value): bool
    {
        // Unicode's whitespace, which `trim()` doesn't know and `\s` lacks the next line character of.
        return is_string($value)
            ? preg_match('/^[\p{Z}\x{85}\t-\r]*$/uD', $value) !== 1
            : $value !== null && $value !== [];
    }

    private static function count(mixed $value): int
    {
        return is_array($value) && array_is_list($value) ? count($value) : 0;
    }

    private static function compare(FormValues $values, string $field, Operand $than): ?int
    {
        return self::order($values->get($field), match (true) {
            $than instanceof OperandField => $values->get($than->field),
            $than instanceof OperandValue => $than->value,
            default => throw new InvalidArgumentException($than::class.' is no operand of the contract.'),
        });
    }

    /** `null` for two values that have no order. */
    public static function order(mixed $value, mixed $other): ?int
    {
        [$a, $b] = [self::number($value), self::number($other)];
        if ($a !== null && $b !== null) {
            return $a <=> $b;
        }
        [$a, $b] = [self::moment($value), self::moment($other)];

        return $a === null || $b === null ? null : strcmp($a, $b) <=> 0;
    }

    // As a double, which is what the browser compares.
    private static function number(mixed $value): ?float
    {
        $isNumber = is_int($value) || is_float($value) || is_string($value) && preg_match('/^-?[0-9]+(\.[0-9]+)?$/D', $value) === 1;

        return $isNumber ? (float) $value : null;
    }

    /** A date or a time as digits of one width, whose order is the text's. */
    private static function moment(mixed $value): ?string
    {
        if (! is_string($value) || preg_match(self::MOMENT, $value, $parts) !== 1) {
            return null;
        }

        return "{$parts[1]}T".($parts[2] ?? '00:00').':'.($parts[3] ?? '00').'.'.str_pad($parts[4] ?? '', 9, '0');
    }
}
