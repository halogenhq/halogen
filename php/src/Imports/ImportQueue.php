<?php

declare(strict_types=1);

namespace Halogen\Imports;

use Halogen\Broadcasting\RunProgress;
use Halogen\Broadcasting\WriteAnnouncer;
use Halogen\Events\ImportEnd;
use Halogen\Events\ImportEnded;
use Halogen\Events\ImportStarted;
use Halogen\Http\Catalog;
use Halogen\Http\ResourceAccess;
use Halogen\I18n\Catalogs;
use Halogen\Notification;
use Halogen\NotificationAction;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Halogen\Resource;
use Halogen\Runs\ActionRun;
use Halogen\Runs\RunKind;
use Halogen\Runs\UserRuns;
use Halogen\Schema\Status;
use Halogen\Support\Csv;
use Halogen\Support\Dispatch;
use Halogen\Support\StoredName;
use Halogen\Transfers\Origin;
use Halogen\Transfers\PanelSession;
use Halogen\Transfers\TransferFiles;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Bus\Batch;
use Illuminate\Cache\Lock;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Encryption\DecryptException;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Bus;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Crypt;
use Illuminate\Validation\ValidationException;
use Throwable;

/** @internal */
final readonly class ImportQueue
{
    public function __construct(private Application $app, private PanelSession $session, private Panels $panels, private ImportReceipts $receipts) {}

    /**
     * @param  list<list<string>>  $rows
     * @param  string  $label  The list's.
     *
     * @throws ValidationException Where the user's last import into the list goes on.
     */
    public function start(ImportRun $run, array $rows, string $label): void
    {
        $this->claim($run);
        try {
            $files = $this->files($run);
            // The user's own rows are beside it. Encrypted, it is also what the server wrote.
            $files->put(ImportRun::manifest($run->origin, $run->id), Crypt::encrypt($run));
            foreach (array_chunk($rows, $run->chunkSize) as $at => $chunk) {
                $files->put($run->chunk($at), json_encode($chunk, JSON_THROW_ON_ERROR));
            }
            Cache::put(self::known($run->origin, $run->id), true, now()->addDays($this->panels->get($run->origin->panel)->exportsRetention * 2));
            Dispatch::event(new ImportStarted($run->origin->panel, $run->resource, $run->origin->user, $run->rows));
            $this->dispatch($run, $label);
        } catch (Throwable $failure) {
            $this->fail($run);

            throw $failure;
        }
    }

    /**
     * Goes on with an import that stopped, after the rows that have their receipts.
     *
     * @return bool Whether it goes on. One that ended, or whose files are gone, can't.
     *
     * @throws ValidationException Where another import of the user's into the list goes on.
     */
    public function retry(Origin $at, string $id, ?string $disk, string $label): bool
    {
        $files = (new TransferFiles($this->panels->get($at->panel), $disk))->disk();
        $manifest = ImportRun::manifest($at, $id);
        if ($files->missing($manifest)) {
            abort_unless(Cache::has(self::known($at, $id)), 404);

            return false;
        }
        $lock = Cache::restoreLock(ImportRun::lock($at), $id);
        if ($lock instanceof Lock && $lock->isOwnedByCurrentProcess()) {
            return true;
        }
        try {
            $run = Crypt::decrypt((string) $files->get($manifest));
        } catch (DecryptException) {
            return false;
        }
        assert($run instanceof ImportRun);
        $this->claim($run);
        try {
            $this->dispatch($run, $label);
        } catch (Throwable $failure) {
            $this->release($run);

            throw $failure;
        }

        return true;
    }

    private function dispatch(ImportRun $run, string $label): void
    {
        $users = $this->app->make(UserRuns::class);
        $users->follow($run->origin, RunKind::Import, $run->id, Catalog::current()->message('imports.progress', ['label' => $label]), $run->rows);
        $batch = Bus::batch(array_map(fn (int $at): WriteImportChunk => new WriteImportChunk($run, $at), range(0, $run->chunks() - 1)))
            ->name(StoredName::of("halogen.import.{$run->slug}"))
            ->progress(static fn () => app(RunProgress::class)->tell($run->origin, $run->id))
            // Once no job of it writes any more, so that another try never meets one.
            ->finally(static function (Batch $batch) use ($run): void {
                match (true) {
                    $batch->hasFailures() => app(self::class)->fail($run),
                    $batch->cancelled() => app(self::class)->cancel($run),
                    default => FinishImport::dispatch($run),
                };
            })
            ->dispatch();
        $users->batched($run->origin, $run->id, $batch->id);
    }

    public function write(ImportRun $run, int $at): void
    {
        $this->app->make(UserRuns::class)->begin($run->origin, $run->id);
        $this->resume($run, fn (Resource $resource, Importer $importer) => $this->app->make(WriteAnnouncer::class)->gather(function () use ($resource, $importer, $run, $at): void {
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
        }));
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
                $isAbsolute = $this->app->make(PanelDefinition::class)->host() !== null;
                $body .= ' '.$catalog->choice('imports.completed.failed', count($errors));
                $message->actions([NotificationAction::make(fn (): string => Catalog::current()->message('imports.completed.download_failures'))->url(route($name, $parameters, absolute: $isAbsolute))->openUrlInNewTab()->markAsRead()]);
            }
            $this->tell($run, $user, $message->body($body));
            $this->clear($run);
            $this->release($run);
            Dispatch::event(new ImportEnded($run->origin->panel, $run->resource, $run->origin->user, $written, count($errors), ImportEnd::Finished, $this->tenantOf($run)));
        });
    }

    /** What it wrote stays, and its user hears that the rest doesn't come, and may try again while its files are kept. */
    public function fail(ImportRun $run): void
    {
        $this->release($run);
        $this->end($run, ImportEnd::Failed);
        try {
            $this->session->asUser($run->origin, function (Authenticatable $user) use ($run): void {
                $message = Notification::make(fn (): string => Catalog::current()->message('imports.failed.title'))
                    ->status(Status::Danger)
                    ->body(fn (): string => Catalog::current()->message('imports.failed.body'));
                if ($this->files($run)->disk()->exists(ImportRun::manifest($run->origin, $run->id))) {
                    $named = $this->app->make(PanelDefinition::class)->tenancy->named($run->origin->tenant);
                    [$name, $parameters] = $run->origin->route($run->slug, 'imports.retry', ['import' => $run->id, ...$named]);
                    $message->actions([NotificationAction::make(fn (): string => Catalog::current()->message('imports.failed.retry'))->runUrl(route($name, $parameters, absolute: false))->markAsRead()->close()]);
                }
                $this->tell($run, $user, $message);
            });
        } catch (AuthorizationException) {
            // The user is gone.
        }
    }

    /** Its user stopped it, so the bell says nothing of it. */
    public function cancel(ImportRun $run): void
    {
        $this->end($run, ImportEnd::Cancelled);
        $this->clear($run);
        $this->release($run);
        try {
            $this->session->asUser($run->origin, fn () => $this->app->make(UserRuns::class)->end($run->origin, $run->id, Notification::make(Catalog::current()->message('imports.cancelled.title'))
                ->status(Status::Warning)
                ->body(Catalog::current()->message('imports.cancelled.body'))
                ->toArray()));
        } catch (AuthorizationException) {
            // The user is gone.
        }
    }

    private function end(ImportRun $run, ImportEnd $end): void
    {
        $failed = count($this->receipts->errors($run));
        Dispatch::event(new ImportEnded($run->origin->panel, $run->resource, $run->origin->user, $this->receipts->count($run->id) - $failed, $failed, $end, $this->tenantOf($run)));
    }

    private function tenantOf(ImportRun $run): int|string|null
    {
        $model = $this->panels->get($run->origin->panel)->tenant;
        $key = $model === null || $run->origin->tenant === null ? null : (new $model)->resolveRouteBinding($run->origin->tenant)?->getKey();

        return is_int($key) || is_string($key) ? $key : null;
    }

    /** @throws ValidationException */
    private function claim(ImportRun $run): void
    {
        if (! Cache::lock(ImportRun::lock($run->origin), ActionRun::LIFETIME, $run->id)->get()) {
            throw ValidationException::withMessages(['file' => Catalog::current()->message('imports.file.running')]);
        }
    }

    private function release(ImportRun $run): void
    {
        Cache::restoreLock(ImportRun::lock($run->origin), $run->id)->release();
    }

    /** What tells an import whose files are gone from one that never was. */
    private static function known(Origin $origin, string $id): string
    {
        return StoredName::key('halogen.import', $origin->directory(), $id);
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
        $reason = Catalog::current()->message('imports.failures.error');
        // A file of failed rows that comes back has their old reasons, in the language that it was made in.
        $reasons = array_map(fn (Catalog $catalog): string => $catalog->message('imports.failures.error'), $this->app->make(Catalogs::class)->all($this->panels->get($run->origin->panel)));
        $kept = array_filter(
            $run->header,
            fn (string $header, int $column): bool => ! in_array($column, $run->sensitive, true) && (! in_array(trim($header), $reasons, true) || in_array($column, $run->positions, true)),
            ARRAY_FILTER_USE_BOTH,
        );
        $rows = [[...array_values($kept), $reason]];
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
            $rows[] = [...array_map(fn (int $column): string => $cells[$column] ?? '', array_keys($kept)), $error];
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

    private function tell(ImportRun $run, Authenticatable $user, Notification $message): void
    {
        assert($user instanceof Model);
        $message->sendToDatabase($user);
        $this->app->make(UserRuns::class)->end($run->origin, $run->id, $message->storedFor($user));
    }
}
