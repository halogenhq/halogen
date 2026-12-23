<?php

declare(strict_types=1);

namespace Halogen\Export;

use Halogen\Http\Catalog;
use Halogen\Schema\Absent;
use Halogen\Schema\ExportColumn as ColumnSchema;
use Illuminate\Validation\ValidationException;

/**
 * The columns that a file may have for a user, in order.
 *
 * @internal
 */
final readonly class Sheet
{
    /** @param list<SheetColumn> $columns */
    public function __construct(public array $columns) {}

    /**
     * @param  list<string>|null  $names
     *
     * @throws ValidationException
     */
    public function choose(?array $names): self
    {
        $unknown = array_values(array_diff($names ?? [], $this->names()))[0] ?? null;
        if ($unknown !== null) {
            throw ValidationException::withMessages(['columns' => Catalog::current()->message('exports.columns.unknown', ['column' => $unknown])]);
        }
        $chosen = array_values(array_filter($this->columns, fn (SheetColumn $column): bool => $names === null ? $column->isSelected : in_array($column->name, $names, true)));

        return $chosen === []
            ? throw ValidationException::withMessages(['columns' => Catalog::current()->message('exports.columns.required')])
            : new self($chosen);
    }

    /** @return list<string> */
    public function names(): array
    {
        return array_map(fn (SheetColumn $column): string => $column->name, $this->columns);
    }

    /** @return list<ExportedColumn> */
    public function exported(): array
    {
        return array_map(fn (SheetColumn $column): ExportedColumn => new ExportedColumn($column->name, $column->label), $this->columns);
    }

    /** @return list<ColumnSchema> */
    public function toSchema(): array
    {
        return array_map(fn (SheetColumn $column): ColumnSchema => new ColumnSchema($column->label, $column->name, $column->isSelected ?: Absent::Property), $this->columns);
    }
}
