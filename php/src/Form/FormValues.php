<?php

declare(strict_types=1);

namespace Halogen\Form;

/**
 * A form's values as its conditions read them.
 *
 * @internal
 */
final readonly class FormValues
{
    /**
     * @param  array<string, mixed>  $values
     * @param  list<string>  $translatable  The fields whose value is a map of content locales.
     * @param  ?string  $locale  The form's first content locale, whose value a condition reads of those.
     * @param  ?self  $around  What the form around an item submits.
     */
    public function __construct(
        private array $values,
        private array $translatable = [],
        private ?string $locale = null,
        private ?self $around = null,
    ) {}

    public function get(string $field): mixed
    {
        if (str_starts_with($field, FieldValue::OUTER)) {
            return $this->around?->get(substr($field, strlen(FieldValue::OUTER)));
        }
        $value = $this->values[$field] ?? null;
        if (! in_array($field, $this->translatable, true)) {
            return $value;
        }

        return is_array($value) ? $value[$this->locale] ?? null : null;
    }

    /** @param list<string> $fields */
    public function without(array $fields): self
    {
        return new self(array_diff_key($this->values, array_flip($fields)), $this->translatable, $this->locale, $this->around);
    }
}
