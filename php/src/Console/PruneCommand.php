<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Files\Uploads;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Illuminate\Console\Command;

final class PruneCommand extends Command
{
    protected $signature = 'halogen:prune';

    protected $description = 'Delete the uploads that no form saved within a day';

    public function handle(Panels $panels): int
    {
        foreach (array_unique(array_map(fn (PanelDefinition $panel): string => $panel->filesDisk, $panels->all())) as $disk) {
            $this->components->info(sprintf('Deleted %d uploads from the disk [%s].', Uploads::prune($disk), $disk));
        }

        return self::SUCCESS;
    }
}
