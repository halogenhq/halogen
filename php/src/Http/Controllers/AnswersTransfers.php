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
        $lens = $this->resource->lens();

        return PanelResources::routeName($this->resource instanceof ManagedResource ? $this->resource->holder : $this->resource).($lens === null ? '' : ".lenses.{$lens->name}");
    }

    private function fileName(): string
    {
        return basename($this->resource->slug());
    }
}
