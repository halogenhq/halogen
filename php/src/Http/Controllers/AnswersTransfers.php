<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\PanelResources;
use Halogen\Relations\ManagedResource;

/** @internal */
trait AnswersTransfers
{
    private function slug(): string
    {
        return PanelResources::routeName($this->resource instanceof ManagedResource ? $this->resource->holder : $this->resource);
    }

    private function fileName(): string
    {
        return basename($this->resource->slug());
    }
}
