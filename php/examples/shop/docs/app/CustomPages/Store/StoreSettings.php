<?php

declare(strict_types=1);

namespace Docs\CustomPages\Store;

// #region panels/pages/settings-store
use Halogen\Action\Input;

final readonly class StoreSettings implements Input
{
    public function __construct(
        public string $store_name,
        public string $support_email,
        public ?string $payment_gateway_key = null,
    ) {}
}
// #endregion panels/pages/settings-store
