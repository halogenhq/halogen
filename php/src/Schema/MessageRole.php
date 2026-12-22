<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum MessageRole: string
{
    case User = 'user';
    case Assistant = 'assistant';
}
