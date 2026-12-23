<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Files\Uploads;
use Halogen\Imports\ImportReceipts;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Transfers\TransferFiles;
use Halogen\Transfers\TransferProblems;
use Illuminate\Console\Command;
use Illuminate\Contracts\Container\Container;

final class PruneCommand extends Command
{
    protected $signature = 'halogen:prune';

    protected $description = 'Delete the uploads that no form saved within a day, and the files of exports and imports and the entries of the activity log past their retention';

    public function handle(Panels $panels, TransferProblems $transfers, ImportReceipts $receipts, Container $container): int
    {
        foreach (array_unique(array_map(fn (PanelDefinition $panel): string => $panel->filesDisk, $panels->all())) as $disk) {
            $this->components->info(sprintf('Deleted %d uploads from the disk [%s].', Uploads::prune($disk), $disk));
        }
        foreach ($panels->all() as $panel) {
            foreach ($transfers->disks($panel, PanelResources::build($panel, $container)) as $disk) {
                $this->components->info(sprintf("Deleted %d files of the [%s] panel's exports and imports from the disk [%s].", TransferFiles::prune($panel, $disk), $panel->id, $disk));
            }
        }
        foreach ($panels->all() as $panel) {
            $log = $panel->activityLog;
            if ($log?->retention !== null) {
                $deleted = $log->model::query()->where('panel', $panel->id)->where('created_at', '<', now()->subDays($log->retention))->toBase()->delete();
                $this->components->info(sprintf("Deleted %d entries of the [%s] panel's activity log.", $deleted, $panel->id));
            }
        }
        $receipts->prune(max(array_map(fn (PanelDefinition $panel): int => $panel->exportsRetention, $panels->all()) ?: [1]));

        return self::SUCCESS;
    }
}
