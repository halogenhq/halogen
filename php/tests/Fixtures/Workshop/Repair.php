<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Workshop;

use Illuminate\Database\Eloquent\Attributes\Guarded;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Support\Carbon;

/**
 * @property int $id
 * @property string $title
 * @property string|null $notes
 * @property Stage|null $stage
 * @property int $position
 * @property int|null $minutes
 * @property string $fee
 * @property bool $paid
 * @property string|null $code
 * @property Carbon|null $due_at
 * @property Carbon|null $ends_at
 * @property Carbon $created_at
 * @property int|null $mechanic_id
 */
#[Guarded([])]
#[UsePolicy(RepairPolicy::class)]
final class Repair extends Model
{
    /** @return BelongsTo<Mechanic, $this> */
    public function mechanic(): BelongsTo
    {
        return $this->belongsTo(Mechanic::class);
    }

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['stage' => Stage::class, 'minutes' => 'integer', 'position' => 'integer', 'fee' => 'decimal:2', 'paid' => 'boolean', 'due_at' => 'datetime', 'ends_at' => 'datetime'];
    }
}
