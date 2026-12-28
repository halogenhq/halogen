<?php

declare(strict_types=1);

namespace Halogen\Entries;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Form\ShownForm;
use Halogen\Schema\Absent;
use Halogen\Schema\ColorEntry as Schema;
use Halogen\Schema\EntryBase;
use Illuminate\Support\Collection;

/** Shows a CSS color, or each of a list, as a swatch that it names. */
final class ColorEntry extends Entry
{
    private bool $isCopyable = false;

    private bool $wraps = false;

    /** @param ModelColumn<*, string|array<mixed>|Collection<array-key, mixed>> $column */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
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
    protected function draw(EntryBase $base, ShownForm $form): Schema
    {
        return new Schema($base, copyable: $this->isCopyable ?: Absent::Property, wrap: $this->wraps ?: Absent::Property);
    }
}
