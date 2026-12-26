<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Discovery;
use Halogen\I18n\Catalogs;
use Halogen\Icons\IconDrawings;
use Halogen\InvalidDeclarations;
use Halogen\PanelChecks;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\RendererBundle;
use Halogen\Support\JsonFiles;
use Illuminate\Console\Command;
use Illuminate\Contracts\Container\Container;

final class CacheCommand extends Command
{
    protected $signature = 'halogen:cache';

    protected $description = 'Check what each panel declares, and cache what it discovers and the files that its pages read';

    /** @throws InvalidDeclarations Which stops `optimize` too, and so a deploy. */
    public function handle(Panels $panels, PanelChecks $checks, JsonFiles $files, Discovery $discovery, Container $container): int
    {
        $files->forget();
        $discovery->forget();
        foreach ($panels->all() as $panel) {
            $checks->run($panel, PanelResources::build($panel, $container));
        }
        $files->cache([
            IconDrawings::FILE,
            ...Catalogs::files(),
            ...array_values(array_unique(array_map(fn (RendererBundle $renderer): string => "{$renderer->directory}/manifest.json", array_filter(array_map(fn (PanelDefinition $panel): ?RendererBundle => $panel->renderer, $panels->all()))))),
        ]);
        $discovery->cache(array_merge(...array_map(fn (PanelDefinition $panel): array => $panel->discovers, $panels->all())));
        $this->components->info('Panels cached successfully.');

        return self::SUCCESS;
    }
}
