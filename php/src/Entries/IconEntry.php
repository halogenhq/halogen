<?php

declare(strict_types=1);

namespace Halogen\Entries;

use BackedEnum;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\AggregateFunction;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Relation;
use Halogen\Form\ShownForm;
use Halogen\Schema\Absent;
use Halogen\Schema\EntryBase;
use Halogen\Schema\IconEntry as Schema;
use Halogen\Schema\IconSize;
use Halogen\Support\ShowsIcon;

final class IconEntry extends Entry
{
    use ShowsIcon;

    private ?IconSize $size = null;

    private bool $wraps = false;

    /**
     * Shows the icon that `icons()` gives a value, or that the value names, as `graduation-cap` does.
     *
     * @param  ModelColumn<*, string|int|bool|BackedEnum>  $column
     */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /**
     * Shows a yes or a no.
     *
     * @param  ModelColumn<*, bool>  $column
     */
    public static function boolean(ModelColumn $column): self
    {
        $icon = new self($column);
        $icon->isBoolean = true;

        return $icon;
    }

    /**
     * Shows whether the relation relates any record.
     *
     * @param  Relation<*>  $relation
     */
    public static function exists(Relation $relation): self
    {
        $icon = new self(new Aggregate(AggregateFunction::Exists, $relation));
        $icon->isBoolean = true;

        return $icon;
    }

    public function size(IconSize $size): self
    {
        $this->size = $size;

        return $this;
    }

    /** Puts the icons of a list on more than one line where they need it. */
    public function wrap(): self
    {
        $this->wraps = true;

        return $this;
    }

    protected function draw(EntryBase $base, ShownForm $form): Schema
    {
        return new Schema($base, ...$this->iconProperties($this->column), size: $this->size ?? Absent::Property, wrap: $this->wraps ?: Absent::Property);
    }
}
