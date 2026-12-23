<?php

declare(strict_types=1);

namespace Docs\Tutorial\Orders;

use Docs\Tutorial\Catalog\Product as CatalogProduct;
use Illuminate\Database\Eloquent\Relations\HasMany;

class Product extends CatalogProduct
{
    // #region getting-started/tutorial-orders/5
    /** @return HasMany<OrderItem, $this> */
    public function orderItems(): HasMany
    {
        return $this->hasMany(OrderItem::class);
    }
    // #endregion getting-started/tutorial-orders/5
}
