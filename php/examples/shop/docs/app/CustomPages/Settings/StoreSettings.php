<?php

declare(strict_types=1);

namespace Docs\CustomPages\Settings;

// #region panels/pages/1
use Halogen\Action\Input;

final readonly class StoreSettings implements Input
{
    public function __construct(
        public string $store_name,
        public string $support_email,
        public ?string $free_shipping_threshold,
    ) {}
}
// #endregion panels/pages/1
