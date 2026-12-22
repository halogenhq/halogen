<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum TextState: string
{
    case Streaming = 'streaming';
    case Done = 'done';
}
