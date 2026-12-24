<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\ActivityLog\ActivityListing;
use Halogen\Http\Answers;
use Halogen\PanelDefinition;
use Halogen\Schema\PageComponent;
use Illuminate\Http\Request;
use Inertia\Inertia;
use Inertia\Response;

/** @internal */
final readonly class ActivityController
{
    public function __construct(private PanelDefinition $panel, private Answers $answers) {}

    public function __invoke(Request $request, ActivityListing $listing): Response
    {
        $ability = $this->panel->activityLog?->ability;
        abort_if($ability === null, 404);
        $this->answers->inspect($ability)->authorize();

        return Inertia::render(PageComponent::ActivityIndex->value, $listing->props($request));
    }
}
