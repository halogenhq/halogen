<?php

declare(strict_types=1);

namespace Halogen\Imports;

use Halogen\Form\Field;
use Halogen\Http\Catalog;
use Halogen\Schema\Absent;
use Halogen\Schema\ImportColumn as ColumnSchema;

/**
 * An import's column with the field that writes it.
 *
 * @internal
 */
final readonly class OfferedColumn
{
    public string $name;

    public string $label;

    /**
     * @param  string|null  $locale  The language whose value the column of a translated field holds.
     * @param  bool  $isFirst  Whether it is the field's only column, or that of the first language.
     */
    public function __construct(public ImportColumn $column, public Field $field, public ?string $locale = null, ?string $language = null, private bool $isFirst = true)
    {
        $label = $column->label ?? $field->resolvedLabel();
        $this->name = $locale === null ? $field->name() : "{$field->name()}_{$locale}";
        $this->label = $language === null ? $label : "{$label} ({$language})";
    }

    /** @return list<string> The headers that it reads unless the user chooses another, in lower case. */
    public function titles(): array
    {
        return array_map(mb_strtolower(...), [$this->name, $this->label, ...($this->locale === null ? $this->column->guesses : [])]);
    }

    public function isRequired(): bool
    {
        return $this->isFirst && $this->column->isMappingRequired;
    }

    public function required(): string
    {
        return Catalog::current()->message('imports.mapping.required', ['column' => $this->label]);
    }

    public function toSchema(): ColumnSchema
    {
        return new ColumnSchema(
            $this->label,
            $this->name,
            example: ($this->isFirst ? $this->column->example : null) ?? Absent::Property,
            guesses: ($this->locale === null ? $this->column->guesses : []) ?: Absent::Property,
            requiredMapping: $this->isRequired() ?: Absent::Property,
        );
    }
}
