<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Absent;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\TextPrime as Schema;

/** A line of text between the fields. */
final class Text extends Layout
{
    use TakesPlace;

    private Color|CustomColor|Absent $color = Absent::Property;

    private function __construct(private readonly string $content) {}

    public static function make(string $content): self
    {
        return new self($content);
    }

    public function color(Color|CustomColor $color): self
    {
        $this->color = $color;

        return $this;
    }

    /** @internal */
    protected function draw(array $children, ShownForm $form): Schema
    {
        return new Schema(
            content: $this->content,
            visibility: $this->shown->toSchema(),
            color: $this->color,
            columnOrder: $this->columnOrder,
            columnSpan: $this->columnSpan,
            columnStart: $this->columnStart,
        );
    }
}
