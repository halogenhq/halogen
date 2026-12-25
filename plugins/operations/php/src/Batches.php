<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Carbon\CarbonImmutable;
use Halogen\Eloquent\Columns;
use Halogen\Stores\ChecksExistence;
use Halogen\Stores\FindsRecords;
use Halogen\Stores\RecordStore;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Illuminate\Bus\BatchFactory;
use Illuminate\Bus\BatchRepository;
use Illuminate\Bus\DatabaseBatchRepository;
use Illuminate\Contracts\Config\Repository as Config;
use Illuminate\Support\Str;
use stdClass;

/**
 * The batches that Laravel's repository keeps. A page of a database's is read with a query. DynamoDB gives the newest first
 * and nothing else, so the newest are sorted here.
 *
 * @extends RecordStore<Batch>
 *
 * @implements FindsRecords<Batch>
 */
final class Batches extends RecordStore implements ChecksExistence, FindsRecords
{
    private const int NEWEST = 500;

    protected string $model = Batch::class;

    public function __construct(
        private readonly BatchRepository $batches,
        private readonly BatchFactory $factory,
        private readonly Config $config,
    ) {}

    public function records(SourceQuery $query): SourcePage
    {
        if (! $this->batches instanceof DatabaseBatchRepository) {
            return new SourcePage(...InMemory::page(collect($this->batches->get(self::NEWEST, null))->map(Batch::of(...)), $query, ['name']));
        }
        $batches = $this->batches->getConnection()->table($this->config->string('queue.batching.table', 'job_batches'));
        if ($query->search !== null) {
            $batches->whereLike('name', "%{$query->search}%");
        }
        $total = $batches->clone()->count();
        foreach ($query->sort as $column => $direction) {
            $batches->orderBy($column, $direction);
        }

        return new SourcePage($batches->offset($query->offset())->limit($query->perPage)->get()->map($this->read(...)), $total);
    }

    public function sortable(Columns $batch): array
    {
        return [$batch->id, $batch->created_at];
    }

    public function isSearchable(): bool
    {
        return true;
    }

    public function find(string $key): ?Batch
    {
        $found = Str::isUuid($key) ? $this->batches->find($key) : null;

        return $found === null ? null : Batch::of($found);
    }

    /** Whoever may list the batches finds every one, so one that `find()` doesn't give is pruned. */
    public function exists(string $key): bool
    {
        return $this->find($key) !== null;
    }

    /** Laravel's repository reads one row at a time. The options stay out, which hold the batch's callbacks. */
    private function read(stdClass $row): Batch
    {
        return Batch::of($this->factory->make(
            $this->batches,
            $row->id,
            $row->name,
            (int) $row->total_jobs,
            (int) $row->pending_jobs,
            (int) $row->failed_jobs,
            (array) json_decode($row->failed_job_ids, true),
            [],
            CarbonImmutable::createFromTimestamp($row->created_at),
            $row->cancelled_at === null ? null : CarbonImmutable::createFromTimestamp($row->cancelled_at),
            $row->finished_at === null ? null : CarbonImmutable::createFromTimestamp($row->finished_at),
        ));
    }
}
