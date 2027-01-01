<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Carbon\CarbonImmutable;
use Illuminate\Database\Eloquent\Model;

/**
 * A job or a queued action that ended, or a task that may still run. It holds no payload, input, output or error.
 *
 * @property int $id
 * @property string $run_id
 * @property RunKind $kind
 * @property string $name What the job calls itself, which is its class unless it has a `displayName()`, or the action's name.
 * @property string $label
 * @property string|null $connection
 * @property string|null $queue
 * @property int|null $attempts
 * @property RunOutcome $outcome
 * @property int|null $duration_ms
 * @property CarbonImmutable|null $started_at
 * @property CarbonImmutable|null $finished_at
 * @property string|null $panel The ID of the panel that an action or a task started in.
 * @property string|null $tenant
 * @property string|null $user_id The key of the user who started it.
 */
final class FinishedJob extends Model
{
    public $timestamps = false;

    protected $table = 'halogen_operations_runs';

    protected $dateFormat = 'Y-m-d H:i:s.v';

    protected $guarded = [];

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['kind' => RunKind::class, 'outcome' => RunOutcome::class, 'started_at' => 'immutable_datetime', 'finished_at' => 'immutable_datetime'];
    }
}
