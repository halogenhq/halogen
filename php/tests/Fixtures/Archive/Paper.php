<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Archive;

use Illuminate\Database\Eloquent\Attributes\Guarded;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\SoftDeletes;

/**
 * @property int $id
 * @property int|null $binder_id
 * @property string $title
 * @property string|null $cover
 * @property string|null $cover_name
 * @property list<string>|null $scans
 * @property array<string, string>|null $scan_names
 * @property string|null $poster
 * @property string|null $receipt
 * @property bool $secret
 */
#[Guarded([])]
#[UsePolicy(ArchivePolicy::class)]
final class Paper extends Model
{
    use SoftDeletes;

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['scans' => 'array', 'scan_names' => 'array', 'secret' => 'boolean'];
    }

    /** @return BelongsTo<Binder, $this> */
    public function binder(): BelongsTo
    {
        return $this->belongsTo(Binder::class);
    }
}
