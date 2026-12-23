<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Absent;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\FieldSlot;
use Halogen\Schema\FieldSlotCharacterCount;
use Halogen\Schema\FieldSlotText;
use Halogen\Schema\Icon;

/** What a field shows after its label or under its input. */
final class Slot
{
    private Color|CustomColor|null $color = null;

    private function __construct(private readonly string|Markdown|null $text, private Icon|CustomIcon|null $icon = null) {}

    public static function text(string|Markdown $text): self
    {
        return new self($text);
    }

    /** An icon alone. */
    public static function icon(Icon|CustomIcon $icon): self
    {
        return new self(null, $icon);
    }

    /** How many characters the value has, out of its `maxLength()`, as the user types. It goes under an input. */
    public static function characterCount(): self
    {
        return new self(null);
    }

    /** Shows an icon before the text. */
    public function prefixIcon(Icon|CustomIcon $icon): self
    {
        $this->icon = $icon;

        return $this;
    }

    public function color(Color|CustomColor $color): self
    {
        $this->color = $color;

        return $this;
    }

    /** @internal */
    public function countsCharacters(): bool
    {
        return $this->text === null && $this->icon === null;
    }

    /** @internal */
    public function toSchema(): FieldSlot
    {
        return $this->countsCharacters()
            ? new FieldSlotCharacterCount
            : new FieldSlotText(
                color: $this->color ?? Absent::Property,
                html: $this->text instanceof Markdown ? $this->text->toHtml() : Absent::Property,
                icon: $this->icon ?? Absent::Property,
                text: is_string($this->text) ? $this->text : Absent::Property,
            );
    }
}
