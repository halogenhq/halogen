<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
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

    /**
     * What shows under each cell's value, in place of a column's.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): (string|null)  $description
     */
    public function descriptionUsing(Closure $description): self
    {
        $this->cellDescription = $description;

        return $this;
    }

    public function tooltip(string $tooltip): self
    {
        $this->tooltip = $tooltip;

        return $this;
    }
}
