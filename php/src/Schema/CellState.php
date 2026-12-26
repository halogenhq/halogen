<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class CellState extends WireObject
{
    public function __construct(
        public Color|CustomColor|Absent $color = Absent::Property,
        public string|Absent $currency = Absent::Property,
        public string|Absent $description = Absent::Property,
        public bool|Absent $disabled = Absent::Property,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
        public string|Absent $label = Absent::Property,
        public string|Absent $peek = Absent::Property,
        public string|Absent $tooltip = Absent::Property,
        public string|Absent $url = Absent::Property,
    ) {}

    /** What this one leaves out comes from the other. */
    public function over(?self $other): self
    {
        if ($other === null) {
            return $this;
        }

        return new self(
            $this->color === Absent::Property ? $other->color : $this->color,
            $this->currency === Absent::Property ? $other->currency : $this->currency,
            $this->description === Absent::Property ? $other->description : $this->description,
            $this->disabled === Absent::Property ? $other->disabled : $this->disabled,
            $this->icon === Absent::Property ? $other->icon : $this->icon,
            $this->label === Absent::Property ? $other->label : $this->label,
            $this->peek === Absent::Property ? $other->peek : $this->peek,
            $this->tooltip === Absent::Property ? $other->tooltip : $this->tooltip,
            $this->url === Absent::Property ? $other->url : $this->url,
        );
    }
}
