<?php

declare(strict_types=1);

namespace Halogen\Table;

use BackedEnum;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\AggregateFunction;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Relation;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\CardRole;
use Halogen\Schema\Icon;
use Halogen\Schema\IconColumn as Schema;
use Halogen\Schema\IconSize;
use Halogen\Support\ShowsIcon;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;

final class IconColumn extends Column
{
    use ShowsIcon, StatesCells;

    private ?IconSize $size = null;

    private bool $wraps = false;

    /**
     * Shows the icon that `icons()` gives a value, or that the value names, as `graduation-cap` does.
     *
     * @param  ModelColumn<Model, string|int|bool|BackedEnum|array<mixed>|Collection<array-key, mixed>>  $column
     */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /**
     * Shows a yes or a no.
     *
     * @param  ModelColumn<Model, bool>  $column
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

    /** The size of each icon, which is large without one. */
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

    public function accepts(): array
    {
        return $this->isBoolean ? [ValueKind::Boolean] : [ValueKind::Text, ValueKind::Number, ValueKind::Boolean, ValueKind::Json];
    }

    public function problems(): array
    {
        return [...parent::problems(), ...($this->opensInNewTab && $this->url === null ? ['has openUrlInNewTab() without a URL: call urlUsing().'] : [])];
    }

    public function toSchema(CardRole|Absent $card): Schema
    {
        return new Schema(
            $this->base($card),
            ...$this->iconProperties($this->column),
            openUrlInNewTab: $this->opensInNewTab ?: Absent::Property,
            size: $this->size ?? Absent::Property,
            wrap: $this->wraps ?: Absent::Property,
        );
    }
}
