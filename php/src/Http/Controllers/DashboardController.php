<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Schema\PageComponent;
use Inertia\Inertia;
use Inertia\Response;

/** @internal */
final class DashboardController
{
    public function __invoke(): Response
    {
        return Inertia::render(PageComponent::Dashboard->value);
    }
}
