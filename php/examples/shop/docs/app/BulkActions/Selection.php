<?php

declare(strict_types=1);

namespace Docs\BulkActions;

// #region actions/bulk-actions/5
use Halogen\Action\Input;

final readonly class Selection implements Input
{
    /** @param list<string> $products */
    public function __construct(public array $products = []) {}
}
// #endregion actions/bulk-actions/5
