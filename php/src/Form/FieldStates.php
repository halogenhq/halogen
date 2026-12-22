<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Expr;
use Halogen\Schema\FieldBase;

/**
 * What the conditions of a form's fields come to for its values. A field that submits nothing reads as null for the others.
 *
 * @internal
 */
final readonly class FieldStates
{
    /**
     * @param  list<string>  $excluded  The fields that submit nothing.
     * @param  list<string>  $required  The fields whose `requiredWhen` holds.
     * @param  list<string>  $unsettled  The fields that still changed in the last round, or none for a form that settled.
     */
    private function __construct(
        public array $excluded,
        public array $required,
        public array $unsettled,
    ) {}

    /** @param list<FieldBase> $fields */
    public static function resolve(array $fields, FormValues $values): self
    {
        $excluded = [];
        $submitted = $values;
        // One round for each field that a chain of them can change, and one that finds nothing to change.
        for ($round = 0; $round <= count($fields); $round++) {
            $before = $excluded;
            $excluded = self::names($fields, fn (FieldBase $field): bool => self::isExcluded($field, $submitted));
            $submitted = $values->without($excluded);
            if ($excluded === $before) {
                $required = self::names($fields, fn (FieldBase $field): bool => ! in_array($field->name, $excluded, true)
                    && self::holds($field->requiredWhen, $submitted));

                return new self($excluded, $required, []);
            }
        }

        return new self($excluded, [], self::names(
            $fields,
            fn (FieldBase $field): bool => in_array($field->name, $excluded, true) !== in_array($field->name, $before, true),
        ));
    }

    private static function isExcluded(FieldBase $field, FormValues $values): bool
    {
        $isHidden = $field->visibleWhen instanceof Expr && ! Condition::holds($field->visibleWhen, $values)
            || self::holds($field->hiddenWhen, $values);

        return $isHidden && $field->dehydratedWhenHidden !== true || self::holds($field->disabledWhen, $values);
    }

    private static function holds(mixed $condition, FormValues $values): bool
    {
        return $condition instanceof Expr && Condition::holds($condition, $values);
    }

    /**
     * @param  list<FieldBase>  $fields
     * @param  callable(FieldBase): bool  $matches
     * @return list<string>
     */
    private static function names(array $fields, callable $matches): array
    {
        return array_map(fn (FieldBase $field): string => $field->name, array_values(array_filter($fields, $matches)));
    }
}
