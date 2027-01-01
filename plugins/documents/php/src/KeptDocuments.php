<?php

declare(strict_types=1);

namespace Halogen\Documents;

use Halogen\Files\EntryFile;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\UniqueConstraintViolationException;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\Mail;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\Str;
use Illuminate\Support\Traits\Localizable;
use LogicException;
use RuntimeException;
use Spatie\LaravelPdf\Facades\Pdf;
use Throwable;

/**
 * The files that the plugin keeps of each record's documents. The application's own code makes one too, such as the listener
 * that an invoice's issue runs: `$documents->keep(Invoice::class, $order)`.
 */
final readonly class KeptDocuments
{
    use Localizable;

    // How often a version that another took meanwhile is counted again.
    private const int ATTEMPTS = 5;

    /** @internal */
    public function __construct(private CurrentTenant $tenant) {}

    /**
     * The newest file of a record's document, or null without one.
     *
     * @param  class-string<Document<*>>  $document
     * @param  string  $key  One of the document's `keysUsing()`.
     */
    public function newest(string $document, Model $record, string $key = ''): ?KeptDocument
    {
        return $this->versions(app($document), $record, $key)->latest('version')->first();
    }

    /**
     * The newest file of a record's document, which it makes when there is none.
     *
     * @template TModel of Model
     *
     * @param  class-string<Document<TModel>>  $document
     * @param  TModel  $record
     * @param  string|null  $by  The name of who makes it, for the Documents page.
     */
    public function keep(string $document, Model $record, string $key = '', ?string $by = null): KeptDocument
    {
        $kept = $this->newest($document, $record, $key);
        if ($kept !== null) {
            return $kept;
        }
        try {
            return $this->store($document, $record, $key, 1, $by);
        } catch (UniqueConstraintViolationException $taken) {
            // Another opening made the first version meanwhile, which both then open.
            return $this->versions(app($document), $record, $key)->latest('version')->lockForUpdate()->first() ?? throw $taken;
        }
    }

    /**
     * Makes another version of a record's document, and leaves the older ones.
     *
     * @template TModel of Model
     *
     * @param  class-string<Document<TModel>>  $document
     * @param  TModel  $record
     * @param  string|null  $by  The name of who makes it, for the Documents page.
     */
    public function remake(string $document, Model $record, string $key = '', ?string $by = null): KeptDocument
    {
        return $this->store($document, $record, $key, null, $by);
    }

    /**
     * The files of the records, newest first, for an entry on their View page:
     * `FileEntry::loaded('documents', app(KeptDocuments::class)->files(...))->disk('local')->visibleFor('viewDocuments')`.
     * The entry's disk is the one that `DOCUMENTS_DISK` names, and whoever sees the entry opens the files.
     *
     * @param  Collection<int, covariant Model>  $records
     * @return array<array-key, list<EntryFile>>
     */
    public function files(Collection $records): array
    {
        $first = $records->first();
        if ($first === null) {
            return [];
        }

        return $this->ofTenant()
            ->where('record_type', $first->getMorphClass())
            ->whereIn('record_key', array_map(self::keyOf(...), array_values($records->all())))
            ->where('disk', self::disk())
            ->latest('id')
            ->get()
            ->groupBy('record_key')
            ->map(fn (Collection $files): array => array_values($files->map(fn (KeptDocument $file): EntryFile => new EntryFile($file->path, $file->name))->all()))
            ->all();
    }

    /**
     * @internal The files of the request's tenant, or those made outside any.
     *
     * @return Builder<KeptDocument>
     */
    public function ofTenant(): Builder
    {
        return KeptDocument::query()->where('tenant', $this->tenantKey());
    }

    /**
     * Prints the document of a record, in its language.
     *
     * @internal
     *
     * @template TModel of Model
     *
     * @param  class-string<Document<TModel>>  $document
     * @param  TModel  $record
     */
    public function printed(string $document, Model $record, string $key): PrintedDocument
    {
        $definition = app($document)->defined();

        return $this->withLocale($definition->locale === null ? null : ($definition->locale)($record), function () use ($document, $record, $key): PrintedDocument {
            // Its labels are the record's language's too.
            $definition = app($document)->defined();
            $pdf = Pdf::view($definition->view, $definition->data === null ? [] : ($definition->data)($record, $key));
            if ($definition->pdf !== null) {
                ($definition->pdf)($pdf, $record);
            }
            $name = $definition->fileName === null ? trim("{$definition->label} ".self::keyOf($record)." {$key}") : ($definition->fileName)($record, $key);

            return new PrintedDocument(PrintedDocument::fileName($name), $pdf->generatePdfContent());
        });
    }

    /**
     * Queues the email of a kept file, and keeps when it went to whom.
     *
     * @internal
     *
     * @template TModel of Model
     *
     * @param  Document<TModel>  $document
     * @param  TModel  $record
     */
    public function send(Document $document, Model $record, KeptDocument $kept, string $recipient, ?string $by): void
    {
        $definition = $document->defined();
        $mail = $definition->mail ?? throw new LogicException($document::class.' is emailed, and has no mailUsing().');
        $locale = $definition->locale === null ? null : ($definition->locale)($record);
        $mailable = $this->withLocale($locale, fn () => $mail($record, $kept));
        Mail::to($recipient)->locale($locale)->queue($mailable);
        DocumentSend::query()->create(['document_id' => $kept->id, 'recipient' => $recipient, 'sent_by' => $by]);
    }

    /** @internal Deletes the files of a document older than the days, in every tenant, and returns how many. */
    public function prune(string $document, int $days): int
    {
        $deleted = 0;
        foreach (KeptDocument::query()->where('document', $document)->where('created_at', '<', Date::now()->subDays($days))->lazyById(100) as $kept) {
            $deleted += $kept->forget() ? 1 : 0;
        }

        return $deleted;
    }

    /**
     * @template TModel of Model
     *
     * @param  class-string<Document<TModel>>  $document
     * @param  TModel  $record
     * @param  int|null  $version  Or null for the one after the newest.
     */
    private function store(string $document, Model $record, string $key, ?int $version, ?string $by): KeptDocument
    {
        $printed = $this->printed($document, $record, $key);
        $id = app($document)->id();
        $disk = self::disk();
        // No one guesses the path, and a version never writes over another's file.
        $path = "documents/{$id}/".Str::ulid().'.pdf';
        if (! Storage::disk($disk)->put($path, $printed->contents)) {
            throw new RuntimeException("The disk [{$disk}] took no document.");
        }
        try {
            // PostgreSQL gives up the caller's whole transaction over a version that another took, unless the row has its own.
            $create = fn (): KeptDocument => (new KeptDocument)->getConnection()->transaction(fn (): KeptDocument => KeptDocument::query()->create([
                'document' => $id,
                'record_type' => $record->getMorphClass(),
                'record_key' => self::keyOf($record),
                'tenant' => $this->tenantKey(),
                'document_key' => $key,
                'version' => $version ?? $this->nextVersion(app($document), $record, $key),
                'disk' => $disk,
                'path' => $path,
                'name' => $printed->name,
                'size' => strlen($printed->contents),
                'made_by' => $by,
            ]));

            return $version === null
                ? retry(self::ATTEMPTS, $create, when: fn (Throwable $failure): bool => $failure instanceof UniqueConstraintViolationException)
                : $create();
        } catch (Throwable $failure) {
            Storage::disk($disk)->delete($path);

            throw $failure;
        }
    }

    /** @param Document<*> $document */
    private function nextVersion(Document $document, Model $record, string $key): int
    {
        $newest = $this->versions($document, $record, $key)->latest('version')->lockForUpdate()->value('version');

        return (is_numeric($newest) ? (int) $newest : 0) + 1;
    }

    /**
     * @param  Document<*>  $document
     * @return Builder<KeptDocument>
     */
    private function versions(Document $document, Model $record, string $key): Builder
    {
        return $this->ofRecord($this->ofTenant(), $document, $record, $key);
    }

    /**
     * @internal
     *
     * @param  Builder<KeptDocument>  $kept
     * @param  Document<*>  $document
     * @return Builder<KeptDocument>
     */
    public function ofRecord(Builder $kept, Document $document, Model $record, string $key): Builder
    {
        return $kept
            ->where('document', $document->id())
            ->where('record_type', $record->getMorphClass())
            ->where('record_key', self::keyOf($record))
            ->where('document_key', $key);
    }

    /** @internal The key of the open tenant, or an empty text outside any. */
    public function tenantKey(): string
    {
        $key = $this->tenant->get()?->getKey();

        return is_scalar($key) ? (string) $key : '';
    }

    private static function keyOf(Model $record): string
    {
        $key = $record->getKey();

        return is_scalar($key) ? (string) $key : throw new LogicException($record::class.' has no key to keep a document by.');
    }

    private static function disk(): string
    {
        $disk = config('halogen-documents.disk');

        return is_string($disk) ? $disk : 'local';
    }
}
