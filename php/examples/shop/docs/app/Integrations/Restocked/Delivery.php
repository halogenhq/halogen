<?php

declare(strict_types=1);

namespace Docs\Integrations\Restocked;

// #region integrations/resource-access/tool-input
use Halogen\Action\Input;

final readonly class Delivery implements Input
{
    public function __construct(public int $cartons) {}
}
// #endregion integrations/resource-access/tool-input
