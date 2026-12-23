<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Ai\AccessTokens;
use Halogen\Ai\OAuth\AuthorizationServer;
use Halogen\Ai\ProgramSettings;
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

    protected $description = 'Delete the uploads that no form saved within a day, the files of exports and imports past their retention, and the tokens that stopped working over a day ago';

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
        $receipts->prune(max(array_map(fn (PanelDefinition $panel): int => $panel->exportsRetention, $panels->all()) ?: [1]));

        $programs = array_map(fn (PanelDefinition $panel): ProgramSettings => $panel->programs, $panels->all());
        if (array_any($programs, fn (ProgramSettings $settings): bool => $settings->hasTokens)) {
            $this->components->info(sprintf('Deleted %d access tokens that expired.', AccessTokens::prune()));
        }
        if (array_any($programs, fn (ProgramSettings $settings): bool => $settings->oauth !== null)) {
            $this->components->info(sprintf('Deleted %d codes and tokens of connected apps.', AuthorizationServer::prune()));
        }

        return self::SUCCESS;
    }
}
