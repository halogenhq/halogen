<?php

declare(strict_types=1);

namespace Halogen\Settings\Tests;

enum Mode: string
{
    case Test = 'test';
    case Live = 'live';
}
