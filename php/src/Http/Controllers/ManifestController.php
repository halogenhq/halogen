<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Panels;
use Illuminate\Http\JsonResponse;

/** @internal */
final class ManifestController
{
    public function __invoke(Panels $panels, string $panel): JsonResponse
    {
        $panel = $panels->get($panel);
        $name = $panel->brandName ?? config()->string('app.name');
        $path = "/{$panel->path}";
        $look = $panel->look;

        return new JsonResponse([
            'name' => $name,
            'short_name' => $name,
            'start_url' => $path,
            'scope' => $path,
            'display' => 'standalone',
            ...($look->touchIcon === null ? [] : ['icons' => [['src' => $look->touchIcon, 'sizes' => '180x180']]]),
            ...($look->themeColor === null ? [] : ['theme_color' => $look->themeColor->light]),
        ], headers: ['Content-Type' => 'application/manifest+json'], options: JSON_UNESCAPED_SLASHES);
    }
}
