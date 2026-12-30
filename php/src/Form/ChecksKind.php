<?php

declare(strict_types=1);

namespace Halogen\Form;

use BackedEnum;
use Closure;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\ValueKind;
use Halogen\Http\Catalog;

/**
 * The rules of a field that takes a value of any kind: one that the column's cast reads.
 *
 * @internal
 */
trait ChecksKind
{
    /** @internal */
    public function validationRules(): array
    {
        $enum = ModelCast::enum($this->cast());

        return match (true) {
            $enum !== null && $this->kind() === ValueKind::Text => [$this->valid(fn (mixed $value): bool => self::isCase($enum, $value))],
            $enum !== null => ['array', $this->valid(fn (mixed $value): bool => is_array($value) && array_all($value, fn (mixed $case): bool => self::isCase($enum, $case)))],
            $this->kind() === ValueKind::Text => ['string'],
            $this->kind() === ValueKind::Number => ['numeric'],
            $this->kind() === ValueKind::Boolean => ['boolean:strict'],
            $this->kind() === ValueKind::Date => ['date'],
            $this->kind() === ValueKind::Json => ['array'],
            $this->takesArray() => [],
            // A list in a plain column would fail in the database.
            default => [$this->valid(is_scalar(...))],
        };
    }

    /** Whether the column holds an array, or what a cast of the host's own makes of one. */
    private function takesArray(): bool
    {
        return ModelCast::isJson($this->cast());
    }

    /** @param class-string<BackedEnum> $enum */
    private static function isCase(string $enum, mixed $case): bool
    {
        return (is_int($case) || is_string($case)) && array_any($enum::cases(), fn (BackedEnum $one): bool => (string) $one->value === (string) $case);
    }

    /**
     * @param  Closure(mixed): bool  $check
     * @return Closure(string, mixed, Closure): void
     */
    private function valid(Closure $check): Closure
    {
        return function (string $attribute, mixed $value, Closure $fail) use ($check): void {
            if (! $check($value)) {
                $fail(Catalog::current()->message('validation.invalid'));
            }
        };
    }
}
