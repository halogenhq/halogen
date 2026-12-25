<?php

declare(strict_types=1);

namespace Halogen\Transfers;

use Halogen\Export\Exporter;
use Halogen\Files\FileStorage;
use Halogen\Imports\Importer;
use Halogen\Imports\ImportReceipts;
use Halogen\PanelDefinition;
use Halogen\Relations\RelationManagers;
use Halogen\Support\OpenSpout;
use Illuminate\Database\DatabaseManager;
use Illuminate\Database\Eloquent\Model;

/**
 * What the panel lacks around its lists' exports and imports.
 *
 * @internal
 */
final readonly class TransferProblems
{
    public function __construct(private RelationManagers $managers, private DatabaseManager $databases, private ImportReceipts $receipts, private OpenSpout $openSpout) {}

    /**
     * What the declarations alone tell.
     *
     * @param  array<\Halogen\Resource<Model>>  $resources
     * @return list<string>
     */
    public function declared(PanelDefinition $panel, array $resources): array
    {
        $transfers = $this->transfers($resources);
        $queued = array_filter($transfers, fn (Exporter|Importer $transfer): bool => $transfer instanceof Importer || $transfer->isQueued);
        $problems = $panel->notifications->isStored || $queued === []
            ? []
            : ['The queue tells the user under the bell that an import or a queued export ended: add databaseNotifications() to the ['.$panel->id.'] panel.'];
        foreach ($this->disks($panel, $resources) as $disk) {
            $storage = (new FileStorage)->onDisk($disk);
            if ($storage->problem() !== null) {
                $problems[] = "The disk [{$disk}], which keeps the files of exports and imports, {$storage->problem()}";
            } elseif ($storage->isPublic() && ! $panel->security->allowsPublicFilesDisk) {
                $problems[] = "The files of exports and imports are on [{$disk}], a public disk, where anyone reads them. Name a private one with `fileDisk()`, or with the panel's `filesDisk()`.";
            }
        }

        return $problems;
    }

    /**
     * Why the panel's imports read CSV files alone, where the application has an OpenSpout that Halogen doesn't use.
     *
     * @param  array<\Halogen\Resource<Model>>  $resources
     */
    public function workbooks(array $resources): ?string
    {
        return $this->openSpout->version !== null && array_any($this->transfers($resources), fn (Exporter|Importer $transfer): bool => $transfer instanceof Importer)
            ? $this->openSpout->problem()
            : null;
    }

    /**
     * Where the files of the queue are. One that streams is on none.
     *
     * @param  array<\Halogen\Resource<Model>>  $resources
     * @return list<string>
     */
    public function disks(PanelDefinition $panel, array $resources): array
    {
        $transfers = $panel->notifications->isStored ? $this->transfers($resources) : [];

        return array_values(array_unique(array_map(fn (Exporter|Importer $transfer): string => $transfer->fileDisk ?? $panel->filesDisk, $transfers)));
    }

    /**
     * What the migrated database tells.
     *
     * @param  array<\Halogen\Resource<Model>>  $resources
     * @return list<string>
     */
    public function migrated(PanelDefinition $panel, array $resources): array
    {
        $transfers = $panel->notifications->isStored ? $this->transfers($resources) : [];
        $hasReceipts = ! array_any($transfers, fn (Exporter|Importer $transfer): bool => $transfer instanceof Importer) || $this->receipts->isMigrated();

        return [
            ...($transfers === [] ? [] : $this->batches()),
            ...($hasReceipts ? [] : ['An import keeps what came of each row in ['.ImportReceipts::TABLE.'], which the database lacks: run `php artisan vendor:publish --tag=halogen-migrations` and migrate.']),
        ];
    }

    /** @return list<string> */
    public function batches(): array
    {
        $table = config()->string('queue.batching.table', 'job_batches');
        $database = config('queue.batching.database');

        return $this->databases->connection(is_string($database) ? $database : null)->getSchemaBuilder()->hasTable($table)
            ? []
            : ["Exports, imports and queued actions run in batches, and the database has no [{$table}] table: run `php artisan make:queue-batches-table` and migrate."];
    }

    /**
     * @param  array<\Halogen\Resource<Model>>  $resources
     * @return list<Exporter|Importer>
     */
    private function transfers(array $resources): array
    {
        $transfers = [];
        foreach ($resources as $resource) {
            array_push($transfers, $resource->resolveExporter(), $resource->resolveImporter());
            foreach ($this->managers->of($resource) as $manager) {
                array_push($transfers, $manager->exporter(), $manager->importer());
            }
        }

        return array_values(array_filter($transfers));
    }
}
