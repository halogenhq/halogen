<?php

declare(strict_types=1);

namespace Docs\Relations\Tabs;

use Docs\Relations;
use Halogen\Schema\Operation;

final class CustomerItems extends Relations\CustomerItems
{
    // #region resources/managing-relationships/eager
    public function hiddenOn(): array
    {
        return [Operation::Edit];
    }
    // #endregion resources/managing-relationships/eager
}
