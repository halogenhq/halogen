<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum ToolCallState: string
{
    case InputAvailable = 'input-available';
    case ApprovalRequested = 'approval-requested';
    case ApprovalResponded = 'approval-responded';
    case OutputAvailable = 'output-available';
    case OutputError = 'output-error';
    case OutputDenied = 'output-denied';
}
