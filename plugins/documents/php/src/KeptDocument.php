<?php

declare(strict_types=1);

namespace Halogen\Documents;

use Carbon\CarbonInterface;
use Illuminate\Contracts\Mail\Attachable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasOne;
use Illuminate\Database\Eloquent\Relations\MorphTo;
use Illuminate\Mail\Attachment;
use Illuminate\Support\Facades\Storage;
use RuntimeException;

/**
 * A file that the plugin keeps: one version of a record's document. An email attaches it as it is.
 *
 * @property int $id
 * @property string $document The ID of its `Document`.
 * @property string $record_type
 * @property string $record_key
 * @property string $tenant The key of the tenant that it was made under, or an empty text.
 * @property string $document_key The key that the user chose, or an empty text.
 * @property int $version Counts from 1, which the first opening makes.
 * @property string $disk
 * @property string $path
 * @property string $name What it opens and downloads as.
 * @property int $size In bytes.
 * @property string|null $made_by The name of the user who made it. Null for the application's own code.
 * @property CarbonInterface|null $created_at
 * @property-read Model|null $record
 * @property-read DocumentSend|null $lastSend
 */
final class KeptDocument extends Model implements Attachable
{
    protected $table = 'halogen_documents';

    protected $guarded = [];

    /** @return MorphTo<Model, $this> */
    public function record(): MorphTo
    {
        return $this->morphTo('record', 'record_type', 'record_key');
    }

    /** @return HasOne<DocumentSend, $this> */
    public function lastSend(): HasOne
    {
        return $this->hasOne(DocumentSend::class, 'document_id')->latestOfMany();
    }

    public function contents(): string
    {
        return Storage::disk($this->disk)->get($this->path) ?? throw new RuntimeException("The disk [{$this->disk}] holds no [{$this->path}].");
    }

    public function toMailAttachment(): Attachment
    {
        return Attachment::fromStorageDisk($this->disk, $this->path)->as($this->name)->withMime('application/pdf');
    }

    /** Deletes the row, and its file once the transaction commits. */
    public function forget(): bool
    {
        if ($this->delete() !== true) {
            return false;
        }
        $this->getConnection()->afterCommit(function (): void {
            if (! Storage::disk($this->disk)->delete($this->path)) {
                report(new RuntimeException("The disk [{$this->disk}] kept [{$this->path}], a document that is deleted. Delete the file by hand."));
            }
        });

        return true;
    }
}
