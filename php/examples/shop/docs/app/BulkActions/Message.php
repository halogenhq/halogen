<?php

declare(strict_types=1);

namespace Docs\BulkActions;

// #region actions/bulk-actions/4
use Halogen\Action\Input;

final readonly class Message implements Input
{
    public function __construct(public string $subject, public string $text) {}
}
// #endregion actions/bulk-actions/4
