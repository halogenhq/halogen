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
     */
    public function __construct(private array $sent, private array $stored, private array $labels, public array $kept = [], array $translatable = [])
    {
        $this->values = new FormValues($sent + array_intersect_key($stored, $labels), $translatable, Translations::current()->first());
    }

    /** @return array<string, mixed> The values of the fields that the user sees, one that they can't change too. */
    public function current(): array
    {
        return $this->sent + $this->stored;
    }

    public function isSent(string $field): bool
    {
        return array_key_exists($field, $this->sent);
    }

    public function label(string $field): string
    {
        return $this->labels[$field] ?? Str::lcfirst((new Name($field))->label());
    }
}
