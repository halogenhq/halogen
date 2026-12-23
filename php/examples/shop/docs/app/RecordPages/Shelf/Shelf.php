<?php

declare(strict_types=1);

namespace Docs\RecordPages\Shelf;

// #region resources/record-pages/2
use Halogen\Action\Input;

/** Where a product sits, and the manual that comes with it. */
final readonly class Shelf implements Input
{
    public function __construct(
        public string $sku,
        public int $category_id,
        public ?string $manual = null,
    ) {}
}
// #endregion resources/record-pages/2
