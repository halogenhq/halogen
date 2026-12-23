<?php

declare(strict_types=1);

namespace Halogen\Support;

use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\ValueColor;
use Halogen\Schema\ValueIcon;
use Halogen\Schema\ValueLabel;
use Halogen\Table\Computed;
use Halogen\Widgets\RelatedTrend;

/**
 * How a column and an entry show a value as an icon.
 *
 * @internal
 */
trait ShowsIcon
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

    public function trueIcon(Icon|CustomIcon $icon): static
    {
        $this->trueIcon = $icon;

        return $this;
    }

    public function falseIcon(Icon|CustomIcon $icon): static
    {
        $this->falseIcon = $icon;

        return $this;
    }

    public function trueColor(Color|CustomColor $color): static
    {
        $this->trueColor = $color;

        return $this;
    }

    public function falseColor(Color|CustomColor $color): static
    {
        $this->falseColor = $color;

        return $this;
    }

    /** @param array<Icon|CustomIcon> $icons By value, as in `['draft' => Icon::Pencil]`. */
    public function icons(array $icons): static
    {
        $this->icons = array_replace($this->icons, $icons);

        return $this;
    }

    /** @param array<Color|CustomColor> $colors By value. */
    public function colors(array $colors): static
    {
        $this->colors = array_replace($this->colors, $colors);

        return $this;
    }

    /** @param array<string> $labels By value, as in `[true => 'Live', false => 'Not live']`. */
    public function labels(array $labels): static
    {
        $this->labels = array_replace($this->labels, $labels);

        return $this;
    }

    /** Shows the label only on hover and focus. */
    public function iconOnly(): static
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

    /**
     * @param  ModelColumn<*, mixed>|RelatedColumn<*, mixed>|Relation<*>|Aggregate|Computed  $of
     * @return array{boolean: true|Absent, colors: list<ValueColor>|Absent, falseColor: Color|CustomColor|Absent, falseIcon: Icon|CustomIcon|Absent, iconOnly: true|Absent, icons: list<ValueIcon>|Absent, labels: list<ValueLabel>|Absent, trueColor: Color|CustomColor|Absent, trueIcon: Icon|CustomIcon|Absent}
     */
    private function iconProperties(ModelColumn|RelatedColumn|Relation|Aggregate|Computed|RelatedTrend $of): array
    {
        return [
            'boolean' => $this->isBoolean ? true : Absent::Property,
            'colors' => ByValue::of($of, $this->colors, fn (mixed $value, Color|CustomColor $color) => new ValueColor($color, $value)),
            'falseColor' => $this->falseColor ?? Absent::Property,
            'falseIcon' => $this->falseIcon ?? Absent::Property,
            'iconOnly' => $this->isIconOnly ? true : Absent::Property,
            'icons' => ByValue::of($of, $this->icons, fn (mixed $value, Icon|CustomIcon $icon) => new ValueIcon($icon, $value)),
            'labels' => ByValue::of($of, $this->labels, fn (mixed $value, string $label) => new ValueLabel($label, $value)),
            'trueColor' => $this->trueColor ?? Absent::Property,
            'trueIcon' => $this->trueIcon ?? Absent::Property,
        ];
    }
}
