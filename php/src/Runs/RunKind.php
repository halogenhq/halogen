<?php

declare(strict_types=1);

namespace Halogen\Runs;

/** @internal */
enum RunKind: string
{
    case Action = 'action';
    case Import = 'import';
    case Export = 'export';
}
