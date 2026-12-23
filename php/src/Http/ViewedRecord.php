<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Schema\Absent;
use Halogen\Schema\EntryStates;
use Halogen\Schema\Infolist;

/**
 * What the user sees of a record in an infolist.
 *
 * @internal
 */
final readonly class ViewedRecord
{
    /** @param list<string> $lazy The keys of the sections that load on their own. */
    public function __construct(public Infolist|Absent $infolist, public EntryStates $states, public array $lazy = []) {}
}
