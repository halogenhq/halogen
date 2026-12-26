<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\DevMcp\DevServer;
use Halogen\DevMcp\FreshProcess;
use Illuminate\Console\Command;

final class McpCommand extends Command
{
    protected $signature = 'halogen:mcp';

    protected $description = "Serve Halogen's docs and the application's panels to a coding agent, over standard input and output";

    public function handle(): int
    {
        $this->laravel->singleton(FreshProcess::class);

        return $this->call('mcp:start', ['handle' => DevServer::HANDLE]);
    }
}
