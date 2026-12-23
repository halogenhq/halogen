<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Column as ModelColumn;
use Illuminate\Database\Eloquent\Model;

/** @internal */
trait DescribesCells
{
    private ?string $tooltip = null;

    /**
     * Shows another column's value under this one's.
     *
     * @param  ModelColumn<Model, mixed>  $column
     */
    public function description(ModelColumn $column): self
    {
        $this->description = $column;

        return $this;
    }

    public function tooltip(string $tooltip): self
    {
        $this->tooltip = $tooltip;

        return $this;
    }
}
