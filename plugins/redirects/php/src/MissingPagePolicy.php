<?php

declare(strict_types=1);

namespace Halogen\Redirects;

/** Only a visit adds a missing page. */
final class MissingPagePolicy
{
    use DecidedByGate;
}
