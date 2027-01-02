<?php

declare(strict_types=1);

namespace Halogen\Entries;

use BackedEnum;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\AggregateFunction;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Relation;
use Halogen\Eloquent\ValueKind;
use Halogen\Form\ShownForm;
use Halogen\Schema\Absent;
use Halogen\Schema\EntryBase;
use Halogen\Schema\IconEntry as Schema;
use Halogen\Schema\IconSize;
use Halogen\Support\ShowsEnum;
use Halogen\Support\ShowsIcon;
use Illuminate\Support\Collection;

final class IconEntry extends Entry
{
    use ShowsEnum, ShowsIcon, StatesOnRecord;

    private ?IconSize $size = null;

    private bool $wraps = false;

    /**
     * Shows the icon that `icons()` gives a value, or that the value names, as `graduation-cap` does.
     *
     * @param  ModelColumn<*, string|int|bool|BackedEnum|array<mixed>|Collection<covariant array-key, covariant mixed>>  $column
     */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /**
     * Shows the icon of the case that the column holds, of the enum that the model casts it to, with its label and its color.
     *
     * @param  ModelColumn<*, BackedEnum|array<array-key, BackedEnum>|Collection<covariant array-key, covariant BackedEnum>>  $column
     */
    public static function enum(ModelColumn $column): self
    {
        return (new self($column))->ofEnum($column->cast());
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

    // A list shows an icon for each of its items.
    public function accepts(): array
    {
        return $this->isBoolean ? [ValueKind::Boolean] : [ValueKind::Text, ValueKind::Number, ValueKind::Boolean, ValueKind::Json];
    }

    /** @internal */
    public function problems(): array
    {
        return [
            ...parent::problems(),
            ...$this->enumProblems(),
            ...($this->isOfEnum && $this->labels !== [] && $this->icons === [] && $this->iconOnRecord === null ? ['shows an enum whose cases have no icon: implement Halogen\HasIcon on it, or call icons().'] : []),
        ];
    }

    /** @internal */
    protected function draw(EntryBase $base, ShownForm $form): Schema
    {
        return new Schema($base, ...$this->iconProperties($this->column), size: $this->size ?? Absent::Property, wrap: $this->wraps ?: Absent::Property);
    }
}
