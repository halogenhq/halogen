<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\CardRole;
use Halogen\Schema\ColorColumn as Schema;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;

/** Shows the CSS color that the column holds, such as `#2563eb`, as a swatch beside its text, or a swatch for each of a list. */
final class ColorColumn extends Column
{
    private bool $isCopyable = false;

    private bool $wraps = false;

    /** @param ModelColumn<Model, string|array<mixed>|Collection<array-key, mixed>> $column */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /** The list's search looks in the column's text. */
    public function searchable(): self
    {
        $this->isSearchable = true;

        return $this;
    }

    /** Adds a button that copies the color. */
    public function copyable(): self
    {
        $this->isCopyable = true;

        return $this;
    }

    /** Puts the swatches of a list on more than one line where they need it. */
    public function wrap(): self
    {
        $this->wraps = true;

        return $this;
    }

    public function accepts(): array
    {
        return [ValueKind::Text, ValueKind::Json];
    }

    /** @internal */
    public function problems(): array
    {
        return [
            ...parent::problems(),
            ...($this->isSearchable && $this->column instanceof ModelColumn && $this->column->cast() !== null && ValueKind::ofCast($this->column->cast()) === ValueKind::Json
                ? ["can't be searchable(), since it holds a list, which the search finds no text in."] : []),
        ];
    }

    /** @internal */
    public function toSchema(CardRole|Absent $card): Schema
    {
        return new Schema($this->base($card), copyable: $this->isCopyable ?: Absent::Property, wrap: $this->wraps ?: Absent::Property);
    }
}
