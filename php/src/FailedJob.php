<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Carbon\CarbonImmutable;
use Illuminate\Database\Eloquent\Model;

/**
 * A job that failed for good, which `FailedJobs` reads from where the application's queue configuration keeps it. Its payload
 * stays out, since it may hold a reset link or a customer's data.
 *
 * @property string $job_id
 * @property string|null $job What `queue:failed` calls it, where its payload names it.
 * @property string $connection
 * @property string $queue
 * @property string $error
 * @property CarbonImmutable $failed_at
 */
final class FailedJob extends Model
{
    public $incrementing = false;

    protected $primaryKey = 'job_id';

    protected $keyType = 'string';

    protected $guarded = [];

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['failed_at' => 'immutable_datetime'];
    }
}
