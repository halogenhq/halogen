<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Schema\ColumnLayout;

/**
 * What `Table::make()` takes: a column, a heading over several, or a part of a card.
 *
 * @internal
 */
interface Laid
{
    /** @return list<Column> */
    public function columns(): array;

    /**
     * Where the shown columns go on a card, or null for a part that shows none.
     *
     * @param  list<string>  $shown
     */
    public function laid(array $shown): ?ColumnLayout;
}
