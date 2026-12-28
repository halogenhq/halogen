<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\CardRole;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\ToggleColumn as Schema;
use Illuminate\Database\Eloquent\Model;

/** A switch in each row. */
final class ToggleColumn extends EditableColumn
{
    private Icon|CustomIcon|null $onIcon = null;

    private Icon|CustomIcon|null $offIcon = null;

    private Color|CustomColor|null $onColor = null;

    private Color|CustomColor|null $offColor = null;

    /** @param ModelColumn<Model, bool> $column */
    public static function make(ModelColumn $column): self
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

    public function accepts(): array
    {
        return [ValueKind::Boolean];
    }

    /** @internal */
    public function toSchema(CardRole|Absent $card): Schema
    {
        return new Schema(
            $this->base($card),
            offColor: $this->offColor ?? Absent::Property,
            offIcon: $this->offIcon ?? Absent::Property,
            onColor: $this->onColor ?? Absent::Property,
            onIcon: $this->onIcon ?? Absent::Property,
            withoutOptimistic: $this->shownWithoutOptimistic(),
        );
    }
}
