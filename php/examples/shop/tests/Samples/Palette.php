<?php

declare(strict_types=1);

namespace Tests\Samples;

use Docs\GlobalSearch\CustomerResource;
use Docs\GlobalSearch\OrderResource;
use Tests\ServesPanel;

/** The customers and the orders of the page on the global search. */
final class Palette
{
    public static function serve(): void
    {
        ServesPanel::serve(ServesPanel::panel()->resources([CustomerResource::class, OrderResource::class]));
    }
}
