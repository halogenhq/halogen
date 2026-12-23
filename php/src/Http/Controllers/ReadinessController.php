<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Doctor\Checkup;
use Halogen\Panels;
use Illuminate\Http\Response;

/** @internal */
final readonly class ReadinessController
{
    // Each request reads the columns of every table, and writes a file.
    public const int PER_MINUTE = 6;

    public function __invoke(Panels $panels, Checkup $checkup, string $panel): Response
    {
        return response()->noContent($checkup->isReady($panels->get($panel)) ? 204 : 503);
    }
}
