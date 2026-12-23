<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Absent;
use Halogen\Schema\Callout as Schema;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;

/** A note beside the fields that they're filled in by. */
final class Callout extends Layout
{
    use TakesPlace;

    private string|Absent $description = Absent::Property;

    private Status|Absent $status = Absent::Property;

    private Icon|CustomIcon|Absent $icon = Absent::Property;

    private Color|CustomColor|Absent $color = Absent::Property;

    private function __construct(private readonly string $heading) {}

    public static function make(string $heading): self
    {
        return new self($heading);
    }

    public function description(string $description): self
    {
        $this->description = $description;

        return $this;
    }

    /** Sets its icon and its color, which `icon()` and `color()` replace. */
    public function status(Status $status): self
    {
        $this->status = $status;

        return $this;
    }

    public function icon(Icon|CustomIcon $icon): self
    {
        $this->icon = $icon;

        return $this;
    }

    public function color(Color|CustomColor $color): self
    {
        $this->color = $color;

        return $this;
    }

    protected function draw(array $children): Schema
    {
        return new Schema(
            heading: $this->heading,
            visibility: $this->shown->toSchema(),
            color: $this->color,
            columnOrder: $this->columnOrder,
            columnSpan: $this->columnSpan,
            columnStart: $this->columnStart,
            description: $this->description,
            icon: $this->icon,
            status: $this->status,
        );
    }
}
