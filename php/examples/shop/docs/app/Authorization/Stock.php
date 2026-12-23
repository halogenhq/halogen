<?php

declare(strict_types=1);

namespace Docs\Authorization;

// #region users-and-access/authorization/scoping-2
final readonly class Stock
{
    public function __construct(private ProductResource $products) {}

    public function runningOut(): int
    {
        return $this->products->scopedQuery()->where('stock', '<', 10)->count();
    }
}
// #endregion users-and-access/authorization/scoping-2
