<?php

declare(strict_types=1);

namespace Docs\Integrations\Feed;

// #region integrations/http-api/feed
final readonly class ProductFeedItem
{
    public function __construct(
        public string $sku,
        public string $name,
        public string $price,
        public bool $inStock,
    ) {}
}
// #endregion integrations/http-api/feed
