<?php

declare(strict_types=1);

namespace Docs\Nested\Badge;

use Docs\Nested;
use Halogen\HasNavigationBadge;
use Halogen\Schema\NavigationBadge;

// #region resources/nested-resources/badge
final class OrderItemResource extends Nested\OrderItemResource implements HasNavigationBadge
{
    public function navigationBadge(): ?NavigationBadge
    {
        $lines = $this->scopedQuery()->count();

        return $lines === 0 ? null : new NavigationBadge((string) $lines);
    }
}
// #endregion resources/nested-resources/badge
