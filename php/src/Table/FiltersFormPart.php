<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Schema\FiltersFormComponent;

interface FiltersFormPart
{
    /**
     * The filters that the part lays out.
     *
     * @internal
     *
     * @return list<string>
     */
    public function names(): array;

    /**
     * @internal
     *
     * @param  list<string>  $shown  The filters that the user sees.
     */
    public function toSchema(array $shown): ?FiltersFormComponent;
}
