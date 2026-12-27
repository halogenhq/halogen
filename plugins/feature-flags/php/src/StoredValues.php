<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Halogen\Eloquent\Columns;
use Halogen\Stores\ChecksExistence;
use Halogen\Stores\FindsRecords;
use Halogen\Stores\RecordStore;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Illuminate\Database\Query\Builder;
use Illuminate\Support\Arr;
use Illuminate\Support\Collection;
use Laravel\Pennant\Feature;
use Laravel\Pennant\GlobalScope;
use stdClass;

/**
 * The values in Pennant's table, of the flags that the application still defines.
 *
 * @extends RecordStore<StoredValue>
 *
 * @implements FindsRecords<StoredValue>
 */
final class StoredValues extends RecordStore implements ChecksExistence, FindsRecords
{
    protected string $model = StoredValue::class;

    public function __construct(private readonly ValueStore $store, private readonly Holders $holders) {}

    public function records(SourceQuery $query): SourcePage
    {
        $flags = isset($query->filters['flag']) ? array_intersect(Feature::defined(), Arr::wrap($query->filters['flag'])) : Feature::defined();
        [$values, $counts] = [$this->store->values()?->whereIn('name', $flags), $this->store->counts($flags)];
        if ($values === null || $counts === null) {
            return new SourcePage([], 0);
        }
        if ($query->search !== null) {
            $values->where(fn (Builder $values): Builder => $values->whereLike('scope', "%{$query->search}%")->orWhereIn('scope', $this->holders->scopes($query->search)));
        }
        $state = FlagState::tryFrom(Arr::first(Arr::wrap($query->filters['state'] ?? null)) ?? '');
        match ($state) {
            FlagState::On => $values->where('value', 'true'),
            FlagState::Off => $values->where('value', 'false'),
            FlagState::Other => $values->whereNotIn('value', ['true', 'false']),
            default => null,
        };
        $total = $query->search === null ? $counts->sum(fn (Counts $of): int => $of->of($state)) : $values->clone()->count();
        foreach ($query->sort as $column => $direction) {
            $values->orderBy($column, $direction);
        }

        return new SourcePage($this->read($values->offset($query->offset())->limit($query->perPage)->get(), $counts), $total);
    }

    public function sortable(Columns $value): array
    {
        return [$value->id, $value->updated_at];
    }

    public function isSearchable(): bool
    {
        return true;
    }

    public function filterable(): array
    {
        return ['flag', 'state'];
    }

    public function find(string $key): ?StoredValue
    {
        $row = $this->row($key)?->first();
        $counts = $row === null ? null : $this->store->counts([$row->name]);

        return $counts === null ? null : $this->read(collect([$row]), $counts)->first();
    }

    public function exists(string $key): bool
    {
        return $this->row($key)?->exists() ?? false;
    }

    /** What the flag has for the scope, or null for nothing. */
    public function of(string $flag, string $scope): ?FlagState
    {
        $value = $this->values()?->where('name', $flag)->where('scope', $scope)->value('value');

        return is_string($value) ? self::state($value) : null;
    }

    private function row(string $key): ?Builder
    {
        return ctype_digit($key) && strlen($key) < 19 ? $this->values()?->where('id', $key) : null;
    }

    private function values(): ?Builder
    {
        return $this->store->values()?->whereIn('name', Feature::defined());
    }

    /**
     * @param  Collection<int, stdClass>  $rows
     * @param  Collection<string, Counts>  $counts
     * @return Collection<int, StoredValue>
     */
    private function read(Collection $rows, Collection $counts): Collection
    {
        $holders = $this->holders->named($rows->pluck('scope'));

        return $rows->map(function (stdClass $row) use ($holders, $counts): StoredValue {
            $holder = $holders[$row->scope] ?? null;
            $state = self::state($row->value);
            $isApplication = $row->scope === Feature::serializeScope(new GlobalScope);

            return new StoredValue([
                'id' => (string) $row->id,
                'flag' => $row->name,
                'scope' => $row->scope,
                'holder' => match (true) {
                    $holder !== null => $holder->link->title,
                    $isApplication => __('The whole application'),
                    $row->scope === Feature::serializeScope(null) => __('Guests'),
                    default => $row->scope,
                },
                'holder_url' => $holder?->link->url,
                'state' => $state,
                'value' => $state === FlagState::Other ? $row->value : null,
                'is_changeable' => ($counts[$row->name]->other ?? 0) === 0 && ($isApplication || $holder !== null && $this->holders->accepts($row->name, $holder->model)),
                'updated_at' => $row->updated_at,
            ]);
        });
    }

    private static function state(string $value): FlagState
    {
        return match ($value) {
            'true' => FlagState::On,
            'false' => FlagState::Off,
            default => FlagState::Other,
        };
    }
}
