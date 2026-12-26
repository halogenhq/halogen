<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\DefaultHome;
use Halogen\Http\PanelHome;
use Halogen\Schema\PageComponent;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\Auth;
use Inertia\Inertia;
use Inertia\Response;

/** @internal */
final class DashboardController
{
    public function __invoke(PanelHome $home, DefaultHome $default): Response|RedirectResponse
    {
        $user = Auth::user();
        $url = $user === null ? null : $home->urlOf($user);

        return $url === null ? Inertia::render(PageComponent::Dashboard->value, $default->props()) : redirect($url);
    }
}
