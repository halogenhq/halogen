<?php

declare(strict_types=1);

namespace Docs\Tables\Filters;

use Halogen\Action\Input;

// #region tables/filters/price-range
final readonly class PriceRange implements Input
{
    public function __construct(public ?string $min, public ?string $max) {}
}
// #endregion tables/filters/price-range
