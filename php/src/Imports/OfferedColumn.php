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

    public function __construct(public ImportColumn $column, public Field $field)
    {
        $this->name = $field->name();
        $this->label = $column->label ?? $field->resolvedLabel();
    }

    /** @return list<string> The headers that it reads unless the user chooses another, in lower case. */
    public function titles(): array
    {
        return array_map(mb_strtolower(...), [$this->name, $this->label, ...$this->column->guesses]);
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
            example: $this->column->example ?? Absent::Property,
            guesses: $this->column->guesses ?: Absent::Property,
            requiredMapping: $this->column->isMappingRequired ?: Absent::Property,
        );
    }
}
