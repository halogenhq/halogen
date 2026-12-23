<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Api\OpenApi;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Illuminate\Console\Command;
use Illuminate\Filesystem\Filesystem;

final class OpenApiCommand extends Command
{
    use NamesPanel, ReadsText;

    protected $signature = 'halogen:openapi
    {--panel=admin : The ID of the panel whose API it describes}
    {--output= : The file to write, in place of the terminal}';

    protected $description = 'Write the OpenAPI document of a panel\'s HTTP API';

    public function handle(Filesystem $files): int
    {
        $panel = $this->panel();
        if ($panel?->programs->api === null) {
            $this->components->error($panel === null ? "No panel has the ID [{$this->panelId()}]." : "The [{$panel->id}] panel serves no API: add `api()` to it.");

            return self::FAILURE;
        }
        $this->laravel->instance(PanelDefinition::class, $panel);
        $this->laravel->forgetInstance(PanelResources::class);
        $document = json_encode($this->laravel->make(OpenApi::class)->document(), JSON_THROW_ON_ERROR | JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
        $output = $this->textOption('output');
        if ($output === null) {
            $this->line($document, verbosity: 'quiet');

            return self::SUCCESS;
        }
        if ($files->put($output, "{$document}\n") === false) {
            $this->components->error("Can't write [{$output}].");

            return self::FAILURE;
        }
        $this->components->info("Wrote [{$output}].");

        return self::SUCCESS;
    }
}
