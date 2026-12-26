<?php

declare(strict_types=1);

namespace Docs\Nested\Badge;

use Docs\Nested;
use Halogen\HasNavigationBadge;
use Halogen\Schema\NavigationBadge;

final class OrderItemResource extends Nested\OrderItemResource implements HasNavigationBadge
{
    // #region resources/nested-resources/badge
    public function navigationBadge(): ?NavigationBadge
    {
        $lines = $this->scopedQuery()->count();

        return $lines === 0 ? null : new NavigationBadge((string) $lines);
    }
    // #endregion resources/nested-resources/badge
}
