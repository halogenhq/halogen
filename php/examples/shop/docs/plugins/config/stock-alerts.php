<?php

declare(strict_types=1);

return [
    // An active product with fewer units runs low.
    'threshold' => (int) env('STOCK_ALERTS_THRESHOLD', 10),
];
