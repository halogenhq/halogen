<?php

declare(strict_types=1);

namespace Halogen\Console;

use Carbon\CarbonInterface;
use Closure;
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
use Illuminate\Contracts\Console\Isolatable;
use Illuminate\Contracts\Container\Container;
use Throwable;

final class PruneCommand extends Command implements Isolatable
{
    protected $signature = 'halogen:prune';

    protected $description = 'Delete the uploads that no form saved within a day, the files of exports, imports and actions, the drafts and the entries of the activity log past their retention, the messages about records that are gone, the conversations with the assistant past theirs, the tokens that stopped working over a day ago, and what the panels\' plugins no longer keep';

    protected $isolated = true;

    private bool $hasFailed = false;

    public function handle(Panels $panels, TransferProblems $transfers, ImportReceipts $receipts, Messages $messages, Drafts $drafts, Container $container): int
    {
        // An application may run the same command twice.
        $this->hasFailed = false;
        foreach (array_unique(array_map(fn (PanelDefinition $panel): string => $panel->filesDisk, $panels->all())) as $disk) {
            $this->part("The uploads on the disk [{$disk}]", fn (): string => sprintf('Deleted %d uploads from the disk [%s].', Uploads::prune($disk), $disk));
        }
        // An import that may be tried again reads its receipts, so its files go last.
        $hasForgotten = $this->part("The record of old imports' rows", function () use ($receipts, $panels): void {
            $receipts->prune(max(array_map(fn (PanelDefinition $panel): int => $panel->exportsRetention, $panels->all()) ?: [1]));
        });
        foreach ($panels->all() as $panel) {
            if ($hasForgotten) {
                $this->pruneTransfers($panel, $transfers, $container);
            }
            $this->pruneRows($panel, $panels, $messages, $drafts, $container);
            foreach ($panel->extensions->prune as [$name, $prune]) {
                $this->part("The {$name} of the [{$panel->id}] panel", fn (): string => sprintf('Deleted %d %s of the [%s] panel.', $prune(), $name, $panel->id));
            }
        }

        $programs = array_map(fn (PanelDefinition $panel): ProgramSettings => $panel->programs, $panels->all());
        if (array_any($programs, fn (ProgramSettings $settings): bool => $settings->hasTokens)) {
            $this->part('The access tokens that expired', fn (): string => sprintf('Deleted %d access tokens that expired.', AccessTokens::prune()));
        }
        if (array_any($programs, fn (ProgramSettings $settings): bool => $settings->oauth !== null)) {
            $this->part('The codes and tokens of connected apps', fn (): string => sprintf('Deleted %d codes and tokens of connected apps.', AuthorizationServer::prune()));
        }

        return $this->hasFailed ? self::FAILURE : self::SUCCESS;
    }

    /** Past the longest prune, so that a run which a crash stopped keeps the next one off for a few hours at most. */
    public function isolationLockExpiresAt(): CarbonInterface
    {
        return now()->addHours(6);
    }

    private function pruneTransfers(PanelDefinition $panel, TransferProblems $transfers, Container $container): void
    {
        $disks = [];
        $this->part("The disks of the [{$panel->id}] panel's exports, imports and actions", function () use (&$disks, $panel, $transfers, $container): void {
            $disks = $transfers->disks($panel, PanelResources::build($panel, $container));
            if (! in_array($panel->filesDisk, $disks, true) && TransferFiles::hasAny($panel)) {
                $disks[] = $panel->filesDisk;
            }
        });
        foreach ($disks as $disk) {
            $this->part("The files of the [{$panel->id}] panel's exports, imports and actions on the disk [{$disk}]", fn (): string => sprintf("Deleted %d files of the [%s] panel's exports, imports and actions from the disk [%s].", TransferFiles::prune($panel, $disk), $panel->id, $disk));
        }
    }

    private function pruneRows(PanelDefinition $panel, Panels $panels, Messages $messages, Drafts $drafts, Container $container): void
    {
        if ($panel->collaboration->discussions !== null) {
            $this->part("The messages of the [{$panel->id}] panel", function () use ($panel, $messages, $container): string {
                $resources = array_filter(PanelResources::build($panel, $container), fn (Resource $resource): bool => $resource->hasDiscussions() && ! $resource instanceof PageResource && $resource->lens() === null);

                return sprintf('Deleted %d messages about records of the [%s] panel that are gone.', $messages->prune($panel, $resources), $panel->id);
            });
        }
        if ($panel->collaboration->keepsDrafts) {
            $this->part("The drafts of the [{$panel->id}] panel", fn (): string => sprintf('Deleted %d drafts of the [%s] panel that nobody edited for %d days.', $drafts->prune("/{$panel->path}", $panel->collaboration->draftRetention), $panel->id, $panel->collaboration->draftRetention));
        }
        $log = $panel->activityLog;
        if ($log?->retention !== null) {
            $this->part("The entries of the [{$panel->id}] panel's activity log", fn (): string => sprintf("Deleted %d entries of the [%s] panel's activity log.", $log->model::query()->where('panel', $panel->id)->where('created_at', '<', now()->subDays($log->retention))->toBase()->delete(), $panel->id));
        }
        if ($panel->assistant !== null) {
            $this->part("The token counts of the [{$panel->id}] panel's assistant", fn () => (new TokenBudget($panel, $panels))->prune());
            $days = $panel->assistant->retention;
            if ($days !== null) {
                $this->part("The conversations with the [{$panel->id}] panel's assistant", fn (): string => sprintf("Deleted %d conversations with the [%s] panel's assistant.", Conversations::prune($panel, $days), $panel->id));
            }
        }
    }

    /**
     * A disk or a table that is down stops its own part alone.
     *
     * @param  Closure(): (string|void)  $prune
     */
    private function part(string $what, Closure $prune): bool
    {
        try {
            $done = $prune();
        } catch (Throwable $error) {
            report($error);
            $this->components->error("{$what} couldn't be deleted: the application's log has the error.");
            $this->hasFailed = true;

            return false;
        }
        if (is_string($done)) {
            $this->components->info($done);
        }

        return true;
    }
}
