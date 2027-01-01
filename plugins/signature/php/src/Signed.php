<?php

declare(strict_types=1);

namespace Halogen\Signature;

use Carbon\CarbonImmutable;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\MorphTo;
use Illuminate\Support\Facades\Storage;
use RuntimeException;

/**
 * A signature that a record holds. Deleting it deletes its picture too, once the transaction commits.
 *
 * @property-read int $id
 * @property-read string $record_type
 * @property-read int|string $record_id
 * @property-read string $name The signature's name among the record's own, such as `receipt`.
 * @property-read string $signer
 * @property-read SigningMethod $method
 * @property-read string|null $statement What the signer agreed to, in the words that they read.
 * @property-read string $disk
 * @property-read string $path
 * @property-read string|null $collected_by The ID of the user who was signed in on the device, or of the one who acted as them.
 * @property-read CarbonImmutable $signed_at
 */
final class Signed extends Model
{
    public $timestamps = false;

    protected $table = 'halogen_signatures';

    protected $guarded = [];

    protected static function booted(): void
    {
        self::deleted(function (self $signed): void {
            $signed->getConnection()->afterCommit(fn () => Storage::disk($signed->disk)->delete($signed->path));
        });
    }

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['method' => SigningMethod::class, 'collected_by' => 'string', 'signed_at' => 'immutable_datetime'];
    }

    /** @return MorphTo<Model, $this> */
    public function record(): MorphTo
    {
        return $this->morphTo();
    }

    /** The bytes of the picture, a PNG of dark ink on white, such as for a PDF or an email. */
    public function picture(): string
    {
        return Storage::disk($this->disk)->get($this->path) ?? throw new RuntimeException("The disk [{$this->disk}] has no picture of the signature [{$this->id}].");
    }

    /**
     * @internal
     *
     * @return Builder<self>
     */
    public static function of(Model $record): Builder
    {
        return self::query()->where('record_type', $record->getMorphClass())->where('record_id', $record->getKey());
    }
}
