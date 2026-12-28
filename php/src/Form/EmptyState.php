<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Absent;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\EmptyState as Schema;
use Halogen\Schema\Icon;

/** Says why there's nothing to fill in, such as before the user chooses what the fields are about. */
final class EmptyState extends Layout
{
    use TakesPlace;

    private string|Absent $description = Absent::Property;

    private Icon|CustomIcon|Absent $icon = Absent::Property;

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

    public function icon(Icon|CustomIcon $icon): self
    {
        $this->icon = $icon;

        return $this;
    }

    /** @internal */
    protected function draw(array $children, ShownForm $form): Schema
    {
        return new Schema(
            heading: $this->heading,
            visibility: $this->shown->toSchema(),
            columnOrder: $this->columnOrder,
            columnSpan: $this->columnSpan,
            columnStart: $this->columnStart,
            description: $this->description,
            icon: $this->icon,
        );
    }
}
