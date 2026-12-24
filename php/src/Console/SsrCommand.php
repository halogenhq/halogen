<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Http\ServerRendering;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Illuminate\Console\Command;

final class SsrCommand extends Command
{
    protected $signature = 'halogen:ssr';

    protected $description = 'Write the panels\' server-side rendering to bootstrap/ssr';

    public function handle(Panels $panels, ServerRendering $rendering): int
    {
        $rendered = array_values(array_filter($panels->all(), fn (PanelDefinition $panel): bool => $panel->rendersOnServer));
        $module = ($rendered[0] ?? null)?->renderer?->serverModule;
        if ($module === null) {
            $this->components->error('No panel renders on the server: add `ssr()` to one.');

            return self::FAILURE;
        }
        $other = array_find($rendered, fn (PanelDefinition $panel): bool => $panel->renderer?->serverModule !== $module);
        if ($other !== null) {
            $this->components->error("The [{$rendered[0]->id}] and [{$other->id}] panels have different renderers, and the application's one SSR server runs one: drop `ssr()` from either.");

            return self::FAILURE;
        }
        if ($rendering->write($module, $rendered)) {
            $this->components->info("The application has a server of its own in `bootstrap/ssr`: hand it Halogen's pages with `halogen.js`.");
        }
        $this->components->success("Wrote the panels' server-side rendering to `bootstrap/ssr`.");
        $this->line('  Run `php artisan inertia:start-ssr` beside the application.');

        return self::SUCCESS;
    }
}
