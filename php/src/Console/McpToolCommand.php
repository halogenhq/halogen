<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\DevMcp\DevServer;
use Illuminate\Console\Command;
use Symfony\Component\Console\Output\OutputInterface;

/** @internal */
final class McpToolCommand extends Command
{
    public const string NAME = 'halogen:mcp-tool';

    protected $signature = self::NAME.' {tool} {arguments}';

    protected $description = 'Answer one call of a tool of halogen:mcp, as JSON';

    protected $hidden = true;

    public function handle(): int
    {
        $tool = array_find(DevServer::TOOLS, fn (string $tool): bool => $tool === $this->argument('tool'));
        if ($tool === null) {
            $this->components->error('The development server has no such tool.');

            return self::FAILURE;
        }
        /** @var string $json */
        $json = $this->argument('arguments');
        /** @var array<string, string> $arguments */
        $arguments = json_decode($json, true, flags: JSON_THROW_ON_ERROR);
        $this->output->writeln(json_encode(app($tool)->respond($arguments), JSON_THROW_ON_ERROR | JSON_PRESERVE_ZERO_FRACTION), OutputInterface::OUTPUT_RAW);

        return self::SUCCESS;
    }
}
