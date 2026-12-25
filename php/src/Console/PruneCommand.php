<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Ai\AccessTokens;
use Halogen\Ai\OAuth\AuthorizationServer;
use Halogen\Ai\ProgramSettings;
use Halogen\Assistant\Conversations;
use Halogen\Assistant\TokenBudget;
use Halogen\Collaboration\Drafts;
use Halogen\Discussions\Messages;
use Halogen\Files\Uploads;
use Halogen\Http\PageResource;
use Halogen\Imports\ImportReceipts;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Resource;
use Halogen\Transfers\TransferFiles;
use Halogen\Transfers\TransferProblems;
use Illuminate\Console\Command;
use Illuminate\Contracts\Container\Container;

final class PruneCommand extends Command
{
    protected $signature = 'halogen:prune';

    protected $description = 'Delete the uploads that no form saved within a day, the files of exports and imports, the drafts and the entries of the activity log past their retention, the messages about records that are gone, the conversations with the assistant past theirs, and the tokens that stopped working over a day ago';

    public function handle(Panels $panels, TransferProblems $transfers, ImportReceipts $receipts, Messages $messages, Drafts $drafts, Container $container): int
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
            if ($panel->collaboration->discussions !== null) {
                $resources = array_filter(PanelResources::build($panel, $container), fn (Resource $resource): bool => $resource->hasDiscussions() && ! $resource instanceof PageResource && $resource->lens() === null);
                $this->components->info(sprintf('Deleted %d messages about records of the [%s] panel that are gone.', $messages->prune($panel, $resources), $panel->id));
            }
            if ($panel->collaboration->keepsDrafts) {
                $this->components->info(sprintf('Deleted %d drafts of the [%s] panel that nobody edited for %d days.', $drafts->prune("/{$panel->path}", $panel->collaboration->draftRetention), $panel->id, $panel->collaboration->draftRetention));
            }
            $log = $panel->activityLog;
            if ($log?->retention !== null) {
                $deleted = $log->model::query()->where('panel', $panel->id)->where('created_at', '<', now()->subDays($log->retention))->toBase()->delete();
                $this->components->info(sprintf("Deleted %d entries of the [%s] panel's activity log.", $deleted, $panel->id));
            }
            if ($panel->assistant !== null) {
                (new TokenBudget($panel, $panels))->prune();
                $days = $panel->assistant->retention;
                if ($days !== null) {
                    $this->components->info(sprintf("Deleted %d conversations with the [%s] panel's assistant.", Conversations::prune($panel, $days), $panel->id));
                }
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
