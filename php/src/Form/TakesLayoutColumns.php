<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Map;
use Halogen\Support\Responsive;

/** @internal */
trait TakesLayoutColumns
{
    /** @var Map<int>|null */
    private ?Map $columns = null;

    /** @param int|array<string, int> $columns As many of these as fit the container, or how many by its size, as in `['default' => 1, 'md' => 2]`. */
    public function columns(int|array $columns): static
    {
        $this->columns = is_int($columns) ? Responsive::columns($columns) : Responsive::counts($columns);

        return $this;
    }

    /** @internal Those of another form, or as many as a form has unless set. */
    public function columnsOf(Form $form): static
    {
        $this->columns = $form->resolvedColumns() ?? Responsive::columns(2);

        return $this;
    }
}
