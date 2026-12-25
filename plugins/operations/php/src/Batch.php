<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Carbon\CarbonImmutable;
use Illuminate\Bus\Batch as QueuedBatch;
use Illuminate\Database\Eloquent\Model;

/**
 * A batch of queued jobs, as it was read.
 *
 * @property string $id
 * @property string|null $name
 * @property BatchState $state
 * @property int $progress The percentage of the jobs that succeeded, as Laravel rounds it.
 * @property int $total_jobs
 * @property int $failed_jobs Those that no retry has run since.
 * @property CarbonImmutable $created_at
 * @property CarbonImmutable|null $finished_at
 */
final class Batch extends Model
{
    public $incrementing = false;

    protected $keyType = 'string';

    protected $guarded = [];

    public static function of(QueuedBatch $batch): self
    {
        return new self([
            'id' => $batch->id,
            'name' => $batch->name === '' ? null : $batch->name,
            'state' => BatchState::of($batch),
            'progress' => $batch->progress(),
            'total_jobs' => $batch->totalJobs,
            // `failedJobs` goes on counting a job whose retry succeeded.
            'failed_jobs' => count($batch->failedJobIds),
            'created_at' => $batch->createdAt,
            'finished_at' => $batch->finishedAt,
        ]);
    }

    /** @return array<string, string> */
    protected function casts(): array
    {
        return [
            'state' => BatchState::class,
            'progress' => 'integer',
            'total_jobs' => 'integer',
            'failed_jobs' => 'integer',
            'created_at' => 'immutable_datetime',
            'finished_at' => 'immutable_datetime',
        ];
    }
}
