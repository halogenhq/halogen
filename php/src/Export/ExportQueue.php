<?php

declare(strict_types=1);

namespace Halogen\Export;

use Generator;
use Halogen\Http\Catalog;
use Halogen\Http\ResourceAccess;
use Halogen\Notification;
use Halogen\NotificationAction;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Halogen\Resource;
use Halogen\Runs\RunKind;
use Halogen\Runs\UserRuns;
use Halogen\Schema\Status;
use Halogen\Transfers\PanelSession;
use Halogen\Transfers\TransferFiles;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Bus\Batch;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Bus;
use Illuminate\Support\LazyCollection;

/**
 * Writes an export in parts that no job's time runs out on, then the file of them all.
 *
 * @internal
 */
final readonly class ExportQueue
{
    // Of the records that one job writes.
    private const int PART = 1_000;

    // Of the jobs that the batch takes at once.
    private const int PARTS = 50;

    public function __construct(private Application $app, private PanelSession $session, private Panels $panels) {}

    /** @param string $label The list's. */
    public function start(ExportRun $run, string $label): void
    {
        $users = $this->app->make(UserRuns::class);
        $users->follow($run->origin, RunKind::Export, $run->id, Catalog::current()->message('exports.dialog.heading', ['label' => $label]));
        $batch = Bus::batch([new PlanExport($run)])
            ->name("halogen: export {$run->slug}")
            ->then(static function () use ($run): void {
                FinishExport::dispatch($run);
            })
            ->catch(static function () use ($run): void {
                FinishExport::dispatch($run, hasFailed: true);
            })
            ->dispatch();
        $users->batched($run->origin, $run->id, $batch->id);
    }

    /** Adds one job for each part of the records, whose keys it takes along. */
    public function plan(ExportRun $run, Batch $batch): void
    {
        $this->app->make(UserRuns::class)->begin($run->origin, $run->id);
        $this->resume($run, function (Resource $resource) use ($run, $batch): void {
            // The batch holds the plan and the parts that an earlier try of it added.
            $added = max(0, $batch->totalJobs - 1);
            $files = $this->files($run);
            // The list may change between two tries, so all of them read the keys of the first.
            if ($files->disk()->missing($run->keys())) {
                $parts = TransferFiles::temporary();
                foreach ($this->app->make(Exports::class)->keys($resource, $run->asked)->chunk(self::PART) as $keys) {
                    fwrite($parts, json_encode(array_values($keys->all()), JSON_THROW_ON_ERROR)."\n");
                }
                rewind($parts);
                $files->put($run->keys(), $parts);
            }
            LazyCollection::make(fn (): Generator => self::lines($files, $run->keys()))
                ->skip($added)
                ->map(function (string $line, int $at) use ($run): WriteExportPart {
                    /** @var list<int|string> $keys */
                    $keys = json_decode($line, true, flags: JSON_THROW_ON_ERROR);

                    return new WriteExportPart($run, $at, $keys);
                })
                ->chunk(self::PARTS)
                ->each(function (LazyCollection $parts) use ($batch, &$added): void {
                    $batch->add($parts->all());
                    $added += $parts->count();
                });
            if ($added === 0) {
                $batch->add([new WriteExportPart($run, 0, [])]);
            }
        });
    }

    /** @param list<int|string> $keys */
    public function write(ExportRun $run, int $at, array $keys): void
    {
        $this->resume($run, function (Resource $resource, Exporter $exporter, Sheet $sheet) use ($run, $at, $keys): void {
            $part = TransferFiles::temporary();
            foreach ($this->app->make(Exports::class)->rows($resource, $exporter, $sheet, $run->asked, $keys, $run->origin->timezone) as $cells) {
                fwrite($part, json_encode(array_map(fn (Cell $cell): array => [$cell->text, $cell->isNumber], $cells), JSON_THROW_ON_ERROR | JSON_INVALID_UTF8_SUBSTITUTE)."\n");
            }
            rewind($part);
            $this->files($run)->put($run->part($at), $part);
        });
    }

    public function finish(ExportRun $run): void
    {
        $this->resume($run, function (Resource $resource, Exporter $exporter, Sheet $sheet, Authenticatable $user) use ($run): void {
            $files = $this->files($run);
            if ($this->app->make(UserRuns::class)->isTold($run->id)) {
                $this->forgetParts($run);

                return;
            }
            $written = 0;
            $file = TransferFiles::temporary();
            $format = $exporter->format($run->format) ?? throw new AuthorizationException;
            $format->write($file, $sheet->exported(), $this->parts($run, $sheet, $files, $written));
            rewind($file);
            $files->put($run->file(), $file);
            [$name, $parameters] = $run->origin->route($run->slug, 'exports.show', ['file' => basename($run->file())]);
            // The bell shows it on the host of each tenant.
            $isAbsolute = $this->app->make(PanelDefinition::class)->host() !== null;
            $this->tell($run, $user, Notification::make(fn (): string => Catalog::current()->message('exports.completed.title'))
                ->status(Status::Success)
                ->body(fn (): string => Catalog::current()->choice('exports.completed.body', $written))
                ->actions([NotificationAction::make(fn (): string => Catalog::current()->message('exports.completed.download'))->url(route($name, $parameters, absolute: $isAbsolute))->openUrlInNewTab()->markAsRead()]));
            $this->forgetParts($run);
        });
    }

    /** Tells the user, whom the panel may refuse by now, and leaves nothing of the export. */
    public function fail(ExportRun $run): void
    {
        if ($this->app->make(UserRuns::class)->isTold($run->id)) {
            return;
        }
        try {
            $this->session->asUser($run->origin, fn (Authenticatable $user) => $this->tell($run, $user, Notification::make(fn (): string => Catalog::current()->message('exports.failed.title'))
                ->status(Status::Danger)
                ->body(fn (): string => Catalog::current()->message('exports.failed.body'))));
        } catch (AuthorizationException) {
            // The user is gone.
        }
        $this->forgetParts($run);
        rescue(fn (): bool => $this->files($run)->disk()->delete($run->file()));
    }

    /** The user is told by now, and `halogen:prune` deletes what a disk that is down keeps. */
    private function forgetParts(ExportRun $run): void
    {
        rescue(fn (): bool => $this->files($run)->disk()->deleteDirectory($run->parts()));
    }

    /** @return Generator<int, list<Cell>> */
    private function parts(ExportRun $run, Sheet $sheet, TransferFiles $files, int &$written): Generator
    {
        $protected = array_map(fn (SheetColumn $column): bool => $column->isProtected(), $sheet->columns);
        $parts = $files->disk()->files($run->parts());
        sort($parts);
        foreach ($parts as $part) {
            foreach (self::lines($files, $part) as $line) {
                /** @var list<array{string, bool}> $cells */
                $cells = json_decode($line, true, flags: JSON_THROW_ON_ERROR);
                $written++;
                yield array_map(fn (array $cell, bool $isProtected): Cell => new Cell($cell[0], $cell[1], $isProtected), $cells, $protected);
            }
        }
    }

    /** @return Generator<int, string> */
    private static function lines(TransferFiles $files, string $path): Generator
    {
        $file = $files->read($path);
        while (($line = fgets($file)) !== false) {
            yield $line;
        }
        fclose($file);
    }

    /**
     * @template TResult
     *
     * @param  callable(\Halogen\Resource<Model>, Exporter, Sheet, Authenticatable): TResult  $run
     * @return TResult
     */
    private function resume(ExportRun $export, callable $run): mixed
    {
        return $this->session->resume($export->origin, function (Resource $resource, Authenticatable $user) use ($export, $run): mixed {
            $exporter = $this->app->make(ResourceAccess::class)->exporter($resource) ?? throw new AuthorizationException;
            $sheet = $this->app->make(Sheets::class)->of($resource, $exporter)->choose($export->columns);
            // The file would mix two sets of columns under one header.
            if ($sheet->names() !== $export->columns) {
                throw new AuthorizationException;
            }

            return $run($resource, $exporter, $sheet, $user);
        });
    }

    private function files(ExportRun $run): TransferFiles
    {
        return new TransferFiles($this->panels->get($run->origin->panel), $run->disk);
    }

    private function tell(ExportRun $run, Authenticatable $user, Notification $message): void
    {
        assert($user instanceof Model);
        $message->sendToDatabase($user);
        $this->app->make(UserRuns::class)->end($run->origin, $run->id, $message->storedFor($user));
    }
}
