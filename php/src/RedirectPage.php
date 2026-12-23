<?php

declare(strict_types=1);

namespace Halogen;

/** Where a save leads. */
enum RedirectPage
{
    case Edit;
    case Index;
    case View;
}
