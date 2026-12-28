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
use Halogen\Schema\ValueIcon;
use Halogen\Support\ShowsEnum;
use Halogen\Support\ShowsIcon;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;

final class IconColumn extends Column
{
    use ShowsEnum, ShowsIcon, StatesCells;

    private ?IconSize $size = null;

    private bool $wraps = false;

    /**
     * Shows the icon that `icons()` gives a value, or that the value names, as `graduation-cap` does.
     *
     * @param  ModelColumn<Model, string|int|bool|BackedEnum|array<mixed>|Collection<covariant array-key, covariant mixed>>  $column
     */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /**
     * Shows the icon of the case that the column holds, of the enum that the model casts it to, with its label and its color.
     *
     * @param  ModelColumn<Model, BackedEnum|array<array-key, BackedEnum>|Collection<covariant array-key, covariant BackedEnum>>  $column
     */
    public static function enum(ModelColumn $column): self
    {
        return (new self($column))->ofEnum($column->cast());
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

    public function summarize(Count $count): self
    {
        $this->summarizers[] = $count;

        return $this;
    }

    /** Puts the icons of a list on more than one line where they need it. */
    public function wrap(): self
    {
        $this->wraps = true;

        return $this;
    }

    /** @return list<mixed> Those that the column gives an icon, or a yes and a no. */
    public function values(): array
    {
        $icons = $this->iconProperties($this->column)['icons'];

        return $this->isBoolean ? [true, false] : ($icons === Absent::Property ? [] : array_map(fn (ValueIcon $icon): mixed => $icon->value, $icons));
    }

    public function accepts(): array
    {
        return $this->isBoolean ? [ValueKind::Boolean] : [ValueKind::Text, ValueKind::Number, ValueKind::Boolean, ValueKind::Json];
    }

    /** @internal */
    public function problems(): array
    {
        return [...parent::problems(), ...$this->enumProblems(), ...array_keys(array_filter([
            'has openUrlInNewTab() without a URL: call urlUsing().' => $this->opensInNewTab && $this->url === null,
            'shows an enum whose cases have no icon: implement Halogen\HasIcon on it, or call icons().' => $this->isOfEnum && $this->labels !== [] && $this->icons === [] && $this->cellIcon === null,
            'counts icons(), and names none with icons().' => $this->values() === [] && array_any($this->summarizers, fn (Summarizer $one): bool => $one instanceof Count && $one->countsIcons),
        ]))];
    }

    /** @internal */
    public function toSchema(CardRole|Absent $card): Schema
    {
        return new Schema(
            $this->base($card),
            ...$this->iconProperties($this->column),
            openUrlInNewTab: $this->opensInNewTab ?: Absent::Property,
            size: $this->size ?? Absent::Property,
            summarizers: $this->summaries(),
            wrap: $this->wraps ?: Absent::Property,
        );
    }
}
