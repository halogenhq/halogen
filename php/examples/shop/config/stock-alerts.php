<?php

declare(strict_types=1);

// #region reference/configuration/1
// #region extending/build-a-plugin/reference-4
return [
    // An active product with fewer units runs low.
    'threshold' => (int) env('STOCK_ALERTS_THRESHOLD', 10),
];
// #endregion extending/build-a-plugin/reference-4
// #endregion reference/configuration/1
