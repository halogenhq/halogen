<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\Eloquent\Columns;
use Halogen\Stores\ChecksExistence;
use Halogen\Stores\DeletesRecords;
use Halogen\Stores\FindsRecords;
use Halogen\Stores\RecordStore;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Illuminate\Database\Query\Builder;
use Illuminate\Queue\Failed\CountableFailedJobProvider;
use Illuminate\Queue\Failed\DatabaseFailedJobProvider;
use Illuminate\Queue\Failed\DatabaseUuidFailedJobProvider;
use Illuminate\Queue\Failed\FailedJobProviderInterface;
use Illuminate\Support\Str;

/**
 * The jobs that Laravel's failed job provider keeps. A page of a database's is read with a query, and those of a file or of
 * DynamoDB, which Laravel reads whole, are sorted here.
 *
 * @extends RecordStore<FailedJob>
 *
 * @implements FindsRecords<FailedJob>
 */
final class FailedJobs extends RecordStore implements ChecksExistence, DeletesRecords, FindsRecords
{
    protected string $model = FailedJob::class;

    public function __construct(private readonly FailedJobProviderInterface $failer) {}

    public function records(SourceQuery $query): SourcePage
    {
        if (! $this->failer instanceof DatabaseUuidFailedJobProvider && ! $this->failer instanceof DatabaseFailedJobProvider) {
            return new SourcePage(...InMemory::page(collect($this->failer->all())->map($this->job(...)), $query, ['queue', 'error']));
        }
        $jobs = $this->failer->getTable();
        // Whoever lists the jobs may open each, with its error.
        if ($query->search !== null) {
            $jobs->where(fn (Builder $jobs): Builder => $jobs->whereLike('queue', "%{$query->search}%")->orWhereLike('exception', "%{$query->search}%"));
        }
        $total = $jobs->clone()->count();
        foreach ($query->sort as $column => $direction) {
            $jobs->orderBy($column === 'job_id' ? 'id' : $column, $direction);
        }

        return new SourcePage($jobs->offset($query->offset())->limit($query->perPage)->get()->map($this->job(...)), $total);
    }

    public function sortable(Columns $job): array
    {
        return [$job->job_id, $job->failed_at];
    }

    public function isSearchable(): bool
    {
        return true;
    }

    public function find(string $key): ?FailedJob
    {
        // The older provider's IDs are numbers, which PostgreSQL compares with nothing else.
        $isId = $this->failer instanceof DatabaseFailedJobProvider ? filter_var($key, FILTER_VALIDATE_INT) !== false : Str::isUuid($key);
        $found = $isId ? $this->failer->find($key) : null;

        return $found === null ? null : $this->job($found);
    }

    /** Whoever may list the failed jobs finds every one, so one that `find()` doesn't give is forgotten. */
    public function exists(string $key): bool
    {
        return $this->find($key) !== null;
    }

    public function delete(string $key): void
    {
        $this->failer->forget($key);
    }

    public function count(): int
    {
        return $this->failer instanceof CountableFailedJobProvider ? $this->failer->count() : count($this->failer->all());
    }

    /** Whether a job goes by the UUID that its events have. The older provider numbers them. */
    public function isKeyedByUuid(): bool
    {
        return ! $this->failer instanceof DatabaseFailedJobProvider;
    }

    private function job(object $found): FailedJob
    {
        $job = (array) $found;
        $payload = json_decode($job['payload'], true);

        return new FailedJob([
            'job_id' => (string) ($this->failer instanceof DatabaseUuidFailedJobProvider ? $job['uuid'] ?? $job['id'] : $job['id']),
            'job' => $payload['displayName'] ?? $payload['job'] ?? null,
            'connection' => $job['connection'],
            'queue' => $job['queue'],
            'error' => $job['exception'],
            'failed_at' => $job['failed_at'],
        ]);
    }
}
