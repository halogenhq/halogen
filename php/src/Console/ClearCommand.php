<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Discovery;
use Halogen\Support\JsonFiles;
use Illuminate\Console\Command;

final class ClearCommand extends Command
{
    protected $signature = 'halogen:clear';

    protected $description = 'Remove what [halogen:cache] cached';

    public function handle(JsonFiles $files, Discovery $discovery): int
    {
        $files->forget();
        $discovery->forget();
        $this->components->info('Panel cache cleared successfully.');

        return self::SUCCESS;
    }
}
