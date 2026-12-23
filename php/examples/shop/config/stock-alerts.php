<?php

declare(strict_types=1);

// #region reference/configuration/1
return [
    // An active product with fewer units runs low.
    'threshold' => (int) env('STOCK_ALERTS_THRESHOLD', 10),
];
// #endregion reference/configuration/1
