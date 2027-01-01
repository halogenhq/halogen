<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum ActivityOriginKind: string
{
    case Mcp = 'mcp';
    case Api = 'api';
    case Assistant = 'assistant';
    case Impersonation = 'impersonation';
}
