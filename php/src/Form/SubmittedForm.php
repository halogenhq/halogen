<?php

declare(strict_types=1);

namespace Halogen\Form;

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
     * @param  array<string, mixed>  $stored  What the record holds of the fields that an update leaves out.
     * @param  array<string, string>  $labels  What a message calls each field.
     */
    public function __construct(private array $sent, array $stored, private array $labels)
    {
        $this->values = new FormValues($sent + $stored);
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
