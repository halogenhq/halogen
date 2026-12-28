<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Absent;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon as Name;
use Halogen\Schema\IconPrime as Schema;

/** An icon between the fields. Without a `label()`, a screen reader passes it by. */
final class Icon extends Layout
{
    use TakesPlace;

    private Color|CustomColor|Absent $color = Absent::Property;

    private string|Absent $label = Absent::Property;

    private function __construct(private readonly Name|CustomIcon $icon) {}

    public static function make(Name|CustomIcon $icon): self
    {
        return new self($icon);
    }

    public function color(Color|CustomColor $color): self
    {
        $this->color = $color;

        return $this;
    }

    /** What a screen reader says for it. */
    public function label(string $label): self
    {
        $this->label = $label;

        return $this;
    }

    /** @internal */
    protected function draw(array $children, ShownForm $form): Schema
    {
        return new Schema(
            icon: $this->icon,
            visibility: $this->shown->toSchema(),
            color: $this->color,
            columnOrder: $this->columnOrder,
            columnSpan: $this->columnSpan,
            columnStart: $this->columnStart,
            label: $this->label,
        );
    }
}
