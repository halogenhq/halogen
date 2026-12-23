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
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\IconColumn as Schema;
use Halogen\Schema\ValueColor;
use Halogen\Schema\ValueIcon;
use Halogen\Schema\ValueLabel;
use Illuminate\Database\Eloquent\Model;

final class IconColumn extends Column
{
    private bool $isBoolean = false;

    private Icon|CustomIcon|null $trueIcon = null;

    private Icon|CustomIcon|null $falseIcon = null;

    private Color|CustomColor|null $trueColor = null;

    private Color|CustomColor|null $falseColor = null;

    /** @var array<Icon|CustomIcon> */
    private array $icons = [];

    /** @var array<Color|CustomColor> */
    private array $colors = [];

    /** @var array<string> */
    private array $labels = [];

    private bool $isIconOnly = false;

    /**
     * Shows the icon that `icons()` gives a value, or that the value names, as `graduation-cap` does.
     *
     * @param  ModelColumn<Model, string|int|bool|BackedEnum>  $column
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

    public function trueIcon(Icon|CustomIcon $icon): self
    {
        $this->trueIcon = $icon;

        return $this;
    }

    public function falseIcon(Icon|CustomIcon $icon): self
    {
        $this->falseIcon = $icon;

        return $this;
    }

    public function trueColor(Color|CustomColor $color): self
    {
        $this->trueColor = $color;

        return $this;
    }

    public function falseColor(Color|CustomColor $color): self
    {
        $this->falseColor = $color;

        return $this;
    }

    /** @param array<Icon|CustomIcon> $icons By value, as in `['draft' => Icon::Pencil]`. */
    public function icons(array $icons): self
    {
        $this->icons = array_replace($this->icons, $icons);

        return $this;
    }

    /** @param array<Color|CustomColor> $colors By value. */
    public function colors(array $colors): self
    {
        $this->colors = array_replace($this->colors, $colors);

        return $this;
    }

    /** @param array<string> $labels By value, as in `[true => 'Live', false => 'Not live']`. */
    public function labels(array $labels): self
    {
        $this->labels = array_replace($this->labels, $labels);

        return $this;
    }

    /** Shows the label only on hover and focus. */
    public function iconOnly(): self
    {
        $this->isIconOnly = true;

        return $this;
    }

    /** @internal Whether the record's value is the name of its icon. */
    public function namesIcon(): bool
    {
        return ! $this->isBoolean && $this->icons === [];
    }

    public function accepts(): array
    {
        return $this->isBoolean ? [ValueKind::Boolean] : [ValueKind::Text, ValueKind::Number, ValueKind::Boolean];
    }

    public function toSchema(CardRole|Absent $card): Schema
    {
        return new Schema(
            $this->base($card),
            boolean: $this->isBoolean ? true : Absent::Property,
            colors: $this->byValue($this->colors, fn (mixed $value, Color|CustomColor $color) => new ValueColor($color, $value)),
            falseColor: $this->falseColor ?? Absent::Property,
            falseIcon: $this->falseIcon ?? Absent::Property,
            iconOnly: $this->isIconOnly ? true : Absent::Property,
            icons: $this->byValue($this->icons, fn (mixed $value, Icon|CustomIcon $icon) => new ValueIcon($icon, $value)),
            labels: $this->byValue($this->labels, fn (mixed $value, string $label) => new ValueLabel($label, $value)),
            trueColor: $this->trueColor ?? Absent::Property,
            trueIcon: $this->trueIcon ?? Absent::Property,
        );
    }
}
