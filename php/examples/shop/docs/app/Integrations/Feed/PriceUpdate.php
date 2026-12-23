<?php

declare(strict_types=1);

namespace Docs\Integrations\Feed;

// #region integrations/http-api/feed
use Halogen\Action\Input;

final readonly class PriceUpdate implements Input
{
    public function __construct(public string $price) {}
}
// #endregion integrations/http-api/feed
