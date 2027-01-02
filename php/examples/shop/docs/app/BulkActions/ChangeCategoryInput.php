<?php

declare(strict_types=1);

namespace Docs\BulkActions;

// #region actions/bulk-actions/change-a-field
use Halogen\Action\Input;

final readonly class ChangeCategoryInput implements Input
{
    public function __construct(public int $category_id) {}
}
// #endregion actions/bulk-actions/change-a-field
