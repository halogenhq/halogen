<?php

declare(strict_types=1);

namespace Halogen\Backup;

use Halogen\Eloquent\Columns;
use Halogen\Stores\ChecksExistence;
use Halogen\Stores\DeletesRecords;
use Halogen\Stores\FindsRecords;
use Halogen\Stores\RecordStore;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Illuminate\Support\Collection;
use Illuminate\Support\Str;
use RuntimeException;
use SortDirection;
use Spatie\Backup\BackupDestination\Backup as StoredBackup;
use Spatie\Backup\BackupDestination\BackupDestination;

/**
 * The archives of every monitored destination.
 *
 * @extends RecordStore<Archive>
 *
 * @implements FindsRecords<Archive>
 */
final class Archives extends RecordStore implements ChecksExistence, DeletesRecords, FindsRecords
{
    protected string $model = Archive::class;

    public function __construct(private readonly Destinations $destinations) {}

    public function records(SourceQuery $query): SourcePage
    {
        $archives = self::of($this->destinations->all());
        if ($query->search !== null) {
            $archives = $archives->filter(fn (Archive $archive): bool => Str::contains("{$archive->name}\n{$archive->backup}\n{$archive->disk}", $query->search, ignoreCase: true));
        }
        $order = array_map(
            fn (string $column, SortDirection $direction): array => [$column, $direction === SortDirection::Descending ? 'desc' : 'asc'],
            array_keys($query->sort),
            array_values($query->sort),
        );

        return new SourcePage($archives->sortBy($order)->slice($query->offset(), $query->perPage), $archives->count());
    }

    public function sortable(Columns $archive): array
    {
        return [$archive->archive_id, $archive->name, $archive->disk, $archive->size, $archive->made_at];
    }

    public function isSearchable(): bool
    {
        return true;
    }

    public function find(string $key): ?Archive
    {
        return self::of($this->destinations->all())->firstWhere('archive_id', $key);
    }

    /** Whoever may list the archives finds every one, so one that `find()` doesn't give is gone. */
    public function exists(string $key): bool
    {
        return $this->find($key) !== null;
    }

    /** Reads the disks again, since another archive may have gone, or this one become the newest, after the list was read. */
    public function delete(string $key): void
    {
        $archive = self::of($this->destinations->read())->firstWhere('archive_id', $key) ?? abort(404);
        abort_if($archive->is_newest, 409, __('It is the newest archive of its destination.'));
        $stored = $this->stored($archive) ?? abort(404);
        $stored->delete();
        $this->destinations->forget();
        if ($stored->exists()) {
            throw new RuntimeException('A disk kept an archive that was to be deleted.');
        }
    }

    /** What laravel-backup reads the archive with, from the listing alone: nothing that a request says names a path. */
    public function stored(Archive $archive): ?StoredBackup
    {
        return BackupDestination::create($archive->disk, $archive->backup)->backups()
            ->first(fn (StoredBackup $backup): bool => Archive::idOf($archive->disk, $backup->path()) === $archive->archive_id);
    }

    /**
     * @param  Collection<int, Destination>  $destinations
     * @return Collection<int, Archive>
     */
    private static function of(Collection $destinations): Collection
    {
        return $destinations->flatMap(fn (Destination $destination): Collection => $destination->archives());
    }
}
