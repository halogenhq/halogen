<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\Failure;
use Halogen\PanelDefinition;
use Halogen\Runs\UserRuns;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;

/** @internal */
final readonly class QueuedRunController
{
    public function destroy(Request $request, UserRuns $runs, PanelDefinition $panel, #[RouteParameter('run')] string $run): RedirectResponse
    {
        Failure::keepsStatus($request);
        abort_unless($runs->cancel($run), 404);

        return redirect()->back(fallback: $panel->url());
    }
}
