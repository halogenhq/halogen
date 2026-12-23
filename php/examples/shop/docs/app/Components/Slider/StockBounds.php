<?php

declare(strict_types=1);

namespace Docs\Components\Slider;

// #region extending/custom-components/11
use Halogen\Action\Input;

// The units at both ends of the slider.
final class StockBounds implements Input
{
    public function __construct(public int $min, public int $max) {}
}
// #endregion extending/custom-components/11
