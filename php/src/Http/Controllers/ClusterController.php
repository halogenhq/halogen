<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Cluster;
use Halogen\Http\PanelNavigation;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Http\RedirectResponse;

/**
 * Leads to the first of the cluster's pages that the user may open.
 *
 * @internal
 */
final class ClusterController
{
    /** @param class-string<Cluster> $cluster */
    public function __invoke(PanelNavigation $navigation, #[RouteParameter('cluster')] string $cluster): RedirectResponse
    {
        $entries = $navigation->inCluster($cluster);
        abort_if($entries === [], 403);

        return redirect($entries[0]->url);
    }
}
