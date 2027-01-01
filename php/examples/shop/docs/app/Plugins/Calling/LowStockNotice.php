<?php

declare(strict_types=1);

namespace Docs\Plugins\Calling;

// #region extending/build-a-plugin/typed-address
use Halogen\Network\PublicNetwork;
use Illuminate\Support\Facades\Http;

final readonly class LowStockNotice
{
    public function __construct(private PublicNetwork $network) {}

    /** Tells the address in the settings that a product runs low. */
    public function send(string $url, string $sku): void
    {
        $this->network->check($url);

        Http::withOptions($this->network->options($url))
            ->post($url, ['low_stock' => $sku])
            ->throw();
    }
}
// #endregion extending/build-a-plugin/typed-address
