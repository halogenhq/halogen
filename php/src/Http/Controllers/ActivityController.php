<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\ActivityLog\ActivityListing;
use Halogen\Schema\PageComponent;
use Illuminate\Http\Request;
use Inertia\Inertia;
use Inertia\Response;

/** @internal */
final readonly class ActivityController
{
    public function __invoke(Request $request, ActivityListing $listing): Response
    {
        return Inertia::render(PageComponent::ActivityIndex->value, $listing->props($request));
    }
}
