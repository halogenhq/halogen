<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Schema\Absent;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\Toggle as Schema;
use Illuminate\Database\Eloquent\Model;

final class Toggle extends Field
{
    use TakesBoolean;

    private Icon|CustomIcon|null $onIcon = null;

    private Icon|CustomIcon|null $offIcon = null;

    private Color|CustomColor|null $onColor = null;

    private Color|CustomColor|null $offColor = null;

    private bool $isInline = true;

    /** @param Column<Model|Input, bool> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    public function onIcon(Icon|CustomIcon $icon): self
    {
        $this->onIcon = $icon;

        return $this;
    }

    public function offIcon(Icon|CustomIcon $icon): self
    {
        $this->offIcon = $icon;

        return $this;
    }

    public function onColor(Color|CustomColor $color): self
    {
        $this->onColor = $color;

        return $this;
    }

    public function offColor(Color|CustomColor $color): self
    {
        $this->offColor = $color;

        return $this;
    }

    /** Puts the label above the switch, as other fields have it. */
    public function withoutInline(): self
    {
        $this->isInline = false;

        return $this;
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            accepted: $this->isAccepted ? true : Absent::Property,
            inline: $this->isInline ? Absent::Property : false,
            offColor: $this->offColor ?? Absent::Property,
            offIcon: $this->offIcon ?? Absent::Property,
            onColor: $this->onColor ?? Absent::Property,
            onIcon: $this->onIcon ?? Absent::Property,
        );
    }
}
