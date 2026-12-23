<?php

declare(strict_types=1);

namespace Docs\CustomPages\Receiving;

// #region panels/pages/2
use Halogen\Action\Input;

final readonly class Arrival implements Input
{
    public function __construct(
        public string $name,
        public string $sku,
        public int $category_id,
        public string $price,
    ) {}
}
// #endregion panels/pages/2
