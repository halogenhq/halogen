<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Schema\Absent;
use Halogen\Schema\Alignment;
use Halogen\Schema\ColumnGroup as Schema;
use Halogen\Schema\ColumnLayout;

/** A heading over several columns. */
final class ColumnGroup implements Laid
{
    private ?Alignment $alignment = null;

    private bool $wrapsHeader = false;

    /** @param list<Column> $columns */
    private function __construct(private readonly string $label, private readonly array $columns) {}

    /** @param list<Column> $columns */
    public static function make(string $label, array $columns): self
    {
        return new self($label, $columns);
    }

    public function alignment(Alignment $alignment): self
    {
        $this->alignment = $alignment;

        return $this;
    }

    /** Wraps the heading onto more lines. */
    public function wrapHeader(): self
    {
        $this->wrapsHeader = true;

        return $this;
    }

    /** @internal */
    public function columns(): array
    {
        return $this->columns;
    }

    /** @internal A card has no header, and `Table::problems()` refuses the two together. */
    public function laid(array $shown): ?ColumnLayout
    {
        return null;
    }

    /**
     * @internal
     *
     * @param  list<string>  $shown
     */
    public function toSchema(array $shown): ?Schema
    {
        $names = array_values(array_intersect(array_map(fn (Column $column): string => $column->name(), $this->columns), $shown));

        return $names === [] ? null : new Schema($names, $this->label, alignment: $this->alignment ?? Absent::Property, wrapHeader: $this->wrapsHeader ?: Absent::Property);
    }
}
