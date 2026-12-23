<?php

declare(strict_types=1);

namespace App\Stores;

// #region resources/custom-data-sources/write
use App\Models\Notice;
use Halogen\Eloquent\Columns;
use Halogen\Stores\ChecksExistence;
use Halogen\Stores\CreatesRecords;
use Halogen\Stores\FindsRecords;
use Halogen\Stores\RecordStore;
use Halogen\Stores\StaleSave;
use Halogen\Stores\UpdatesRecords;
use Halogen\Stores\VersionsRecords;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Query\Builder;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Str;
use SortDirection;
use stdClass;

/**
 * @extends RecordStore<Notice>
 *
 * @implements CreatesRecords<Notice>
 * @implements FindsRecords<Notice>
 * @implements UpdatesRecords<Notice>
 * @implements VersionsRecords<Notice>
 */
final class Notices extends RecordStore implements ChecksExistence, CreatesRecords, FindsRecords, UpdatesRecords, VersionsRecords
{
    protected string $model = Notice::class;

    public function records(SourceQuery $query): SourcePage
    {
        $rows = $this->notices()
            ->orderBy('key', $query->sort['key'] === SortDirection::Descending ? 'desc' : 'asc')
            ->offset($query->offset())
            ->limit($query->limit())
            ->get();

        return new SourcePage($rows->map($this->notice(...)));
    }

    public function sortable(Columns $notice): array
    {
        return [$notice->key];
    }

    public function find(string $key): ?Notice
    {
        $row = $this->notices()->where('key', $key)->first();

        return $row === null ? null : $this->notice($row);
    }

    public function create(Model $notice): Notice
    {
        $notice->key = (string) Str::ulid();
        $notice->revision = 1;
        $this->notices()->insert($notice->only('key', 'body', 'revision'));

        return $notice;
    }

    public function version(Model $notice): string
    {
        return (string) $notice->revision;
    }

    public function update(string $key, Model $notice, ?string $version): Notice
    {
        // Revisions start at 1, so a version that isn't one matches none.
        $revision = ctype_digit($version ?? '') ? (int) $version : 0;
        $written = $this->notices()
            ->where('key', $key)
            ->where('revision', $revision)
            ->update(['body' => $notice->body, 'revision' => $revision + 1]);
        $current = $this->find($key) ?? abort(404);

        return $written === 0 ? throw new StaleSave($current) : $current;
    }

    public function exists(string $key): bool
    {
        return $this->notices()->where('key', $key)->exists();
    }

    private function notices(): Builder
    {
        return DB::table('storefront_notices');
    }

    private function notice(stdClass $row): Notice
    {
        return (new Notice)->forceFill(['key' => $row->key, 'body' => $row->body, 'revision' => $row->revision]);
    }
}
// #endregion resources/custom-data-sources/write
