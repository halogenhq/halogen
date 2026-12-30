<?php

declare(strict_types=1);

namespace Halogen\Entries;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Form\ShownForm;
use Halogen\Schema\Absent;
use Halogen\Schema\EntryBase;
use Halogen\Schema\KeyValueEntry as Schema;
use Illuminate\Support\Collection;

/** Shows an object of texts, or a list of pairs that keeps their order, as the rows of a table. */
final class KeyValueEntry extends Entry
{
    private ?string $keyLabel = null;

    private ?string $valueLabel = null;

    /** @param ModelColumn<*, array<mixed>|Collection<array-key, mixed>> $column */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    public function keyLabel(string $label): self
    {
        $this->keyLabel = $label;

        return $this;
    }

    public function valueLabel(string $label): self
    {
        $this->valueLabel = $label;

        return $this;
    }

    public function accepts(): array
    {
        return [ValueKind::Json];
    }

    /** @internal */
    protected function draw(EntryBase $base, ShownForm $form): Schema
    {
        return new Schema($base, keyLabel: $this->keyLabel ?? Absent::Property, valueLabel: $this->valueLabel ?? Absent::Property);
    }
}
