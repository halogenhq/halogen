<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\I18n\Translations;
use Halogen\Support\Name;
use Illuminate\Support\Str;

/**
 * What a rule reads of the other fields. One that submits nothing reads as null.
 *
 * @internal
 */
final readonly class SubmittedForm
{
    public FormValues $values;

    /**
     * @param  array<string, mixed>  $sent
     * @param  array<string, mixed>  $stored  What the record holds of the fields that the user sees.
     * @param  array<string, string>  $labels  What a message calls each field that the form submits.
     * @param  list<array<string, mixed>>  $kept  The stored values whose choices the form may keep.
     * @param  list<string>  $translatable  The fields that hold a value for each language.
     * @param  ?self  $around  The form that an item is of.
     * @param  array<string, Field>  $fields
     */
    public function __construct(private array $sent, private array $stored, private array $labels, public array $kept = [], array $translatable = [], private ?self $around = null, private array $fields = [])
    {
        $this->values = new FormValues($sent + array_intersect_key($stored, $labels), $translatable, Translations::current()->first(), $around?->values);
    }

    /** The value of a field that the user sees, one that they can't change too. */
    public function current(string $field): mixed
    {
        return $this->around !== null && str_starts_with($field, FieldValue::OUTER)
            ? $this->around->current(substr($field, strlen(FieldValue::OUTER)))
            : ($this->sent + $this->stored)[$field] ?? null;
    }

    public function isSent(string $field): bool
    {
        return array_key_exists($field, $this->sent);
    }

    public function field(string $field): ?Field
    {
        return $this->around !== null && str_starts_with($field, FieldValue::OUTER)
            ? $this->around->field(substr($field, strlen(FieldValue::OUTER)))
            : $this->fields[$field] ?? null;
    }

    public function label(string $field): string
    {
        return $this->labels[$field] ?? Str::lcfirst((new Name($field))->label());
    }
}
