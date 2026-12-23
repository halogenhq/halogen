<?php

declare(strict_types=1);

namespace Halogen\Form;

/**
 * A field of a form or of an item in one of its lists, and its value.
 *
 * @internal
 */
final readonly class FieldAt
{
    /**
     * @param  string  $path  Where the value is, as in `speakers.0.name`.
     * @param  string  $place  Where the field is, as in `speakers.name`, whatever the item.
     * @param  array<string, mixed>  $values  Those of the fields beside it.
     */
    public function __construct(public Field $field, public mixed $value, public string $path, public string $place, public array $values) {}
}
