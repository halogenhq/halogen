<?php

declare(strict_types=1);

namespace Halogen\Imports;

use Halogen\Events\ImportEnded;
use Halogen\Events\ImportStarted;
use Halogen\Http\Catalog;
use Halogen\Http\ResourceAccess;
use Halogen\Notification;
use Halogen\NotificationAction;
use Halogen\Panels;
use Halogen\Resource;
use Halogen\Schema\Status;
use Halogen\Support\Csv;
use Halogen\Transfers\PanelSession;
use Halogen\Transfers\TransferFiles;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Bus\Batch;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Bus;

/** @internal */
final readonly class ImportQueue
{
    public function __construct(private Application $app, private PanelSession $session, private Panels $panels, private ImportReceipts $receipts) {}

    /** @param list<list<string>> $rows */
    public function start(ImportRun $run, array $rows): void
    {
        $files = $this->files($run);
        foreach (array_chunk($rows, $run->chunkSize) as $at => $chunk) {
            $files->put($run->chunk($at), json_encode($chunk, JSON_THROW_ON_ERROR));
        }
        event(new ImportStarted($run->origin->panel, $run->resource, $run->origin->user, $run->rows));
        Bus::batch(array_map(fn (int $at): WriteImportChunk => new WriteImportChunk($run, $at), range(0, $run->chunks() - 1)))
            ->name("halogen: import {$run->slug}")
            ->then(static function () use ($run): void {
                FinishImport::dispatch($run);
            })
            ->catch(static fn (Batch $batch) => app(self::class)->fail($run))
            ->dispatch();
    }

    public function write(ImportRun $run, int $at): void
    {
        $this->resume($run, function (Resource $resource, Importer $importer) use ($run, $at): void {
            /** @var list<list<string>> $rows */
            $rows = json_decode((string) stream_get_contents($this->files($run)->read($run->chunk($at))), true, flags: JSON_THROW_ON_ERROR);
            $first = $at * $run->chunkSize;
            $done = $this->receipts->done($run, $first, count($rows));
            foreach ($rows as $offset => $cells) {
                $line = $first + $offset;
                if (isset($done[$line])) {
                    continue;
                }
                $error = $this->app->make(RowImport::class)->write($resource, $importer, $run, $line, $cells);
                if ($error !== null) {
                    $this->receipts->keep($run, $line, $error);
                }
            }
        });
    }

    public function finish(ImportRun $run): void
    {
        $files = $this->files($run);
        // Another try told the user.
        if ($files->disk()->directoryMissing($run->parts())) {
            return;
        }
        $this->session->asUser($run->origin, function (Authenticatable $user) use ($run, $files): void {
            $errors = $this->receipts->errors($run);
            $written = $run->rows - count($errors);
            $catalog = Catalog::current();
            $body = $catalog->choice('imports.completed.body', $written);
            $message = Notification::make(fn (): string => Catalog::current()->message('imports.completed.title'))->status($errors === [] ? Status::Success : Status::Warning);
            if ($errors !== []) {
                $files->put(ImportRun::failures($run->origin, $run->id), $this->failures($run, $files, $errors));
                [$name, $parameters] = $run->origin->route($run->slug, 'imports.failures', ['import' => $run->id]);
                $body .= ' '.$catalog->choice('imports.completed.failed', count($errors));
                $message->actions([NotificationAction::make(fn (): string => Catalog::current()->message('imports.completed.download_failures'))->url(route($name, $parameters, absolute: false))->openUrlInNewTab()->markAsRead()]);
            }
            $this->tell($user, $message->body($body));
            $this->clear($run);
            event(new ImportEnded($run->origin->panel, $run->resource, $run->origin->user, $written, count($errors), isStopped: false));
        });
    }

    /** What it wrote stays, and its user hears that the rest doesn't come. */
    public function fail(ImportRun $run): void
    {
        $failed = count($this->receipts->errors($run));
        $written = $this->receipts->count($run) - $failed;
        $this->clear($run);
        event(new ImportEnded($run->origin->panel, $run->resource, $run->origin->user, $written, $failed, isStopped: true));
        try {
            $this->session->asUser($run->origin, fn (Authenticatable $user) => $this->tell($user, Notification::make(fn (): string => Catalog::current()->message('imports.failed.title'))
                ->status(Status::Danger)
                ->body(fn (): string => Catalog::current()->message('imports.failed.body'))));
        } catch (AuthorizationException) {
            // The user is gone.
        }
    }

    private function clear(ImportRun $run): void
    {
        $this->files($run)->disk()->deleteDirectory($run->parts());
        $this->receipts->forget($run);
    }

    /**
     * The file's rows that wrote nothing, each with the reason.
     *
     * @param  array<int, string>  $errors
     */
    private function failures(ImportRun $run, TransferFiles $files, array $errors): string
    {
        $sensitive = array_flip($run->sensitive);
        $rows = [[...$run->header, Catalog::current()->message('imports.failures.error')]];
        $lines = [];
        $read = null;
        foreach ($errors as $line => $error) {
            $at = intdiv($line, $run->chunkSize);
            if ($at !== $read) {
                /** @var list<list<string>> $lines */
                $lines = json_decode((string) stream_get_contents($files->read($run->chunk($at))), true, flags: JSON_THROW_ON_ERROR);
                $read = $at;
            }
            $cells = $lines[$line % $run->chunkSize] ?? [];
            $rows[] = [...array_map(fn (int $column): string => isset($sensitive[$column]) ? '' : $cells[$column] ?? '', array_keys($run->header)), $error];
        }

        return Csv::text($rows);
    }

    /** @param callable(\Halogen\Resource<Model>, Importer): void $run */
    private function resume(ImportRun $import, callable $run): void
    {
        $this->session->resume($import->origin, function (Resource $resource) use ($run): void {
            $run($resource, $this->app->make(ResourceAccess::class)->importer($resource) ?? throw new AuthorizationException);
        });
    }

    private function files(ImportRun $run): TransferFiles
    {
        return new TransferFiles($this->panels->get($run->origin->panel), $run->disk);
    }

    private function tell(Authenticatable $user, Notification $message): void
    {
        assert($user instanceof Model);
        $message->sendToDatabase($user);
    }
}
