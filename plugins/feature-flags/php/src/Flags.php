<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Halogen\Eloquent\Columns;
use Halogen\Stores\ChecksExistence;
use Halogen\Stores\FindsRecords;
use Halogen\Stores\RecordStore;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Illuminate\Support\Collection;
use Illuminate\Support\Str;
use Laravel\Pennant\Feature;
use SortDirection;

/**
 * The flags that the application defines. None is checked here, which would store a value.
 *
 * @extends RecordStore<Flag>
 *
 * @implements FindsRecords<Flag>
 */
final class Flags extends RecordStore implements ChecksExistence, FindsRecords
{
    protected string $model = Flag::class;

    public function __construct(private readonly ValueStore $store, private readonly Holders $holders) {}

    public function records(SourceQuery $query): SourcePage
    {
        $names = collect(Feature::defined())
            ->filter(fn (string $name): bool => $query->search === null || Str::contains($name, $query->search, ignoreCase: true))
            ->sort(SORT_NATURAL | SORT_FLAG_CASE);
        if (($query->sort['id'] ?? null) === SortDirection::Descending) {
            $names = $names->reverse();
        }

        return new SourcePage($this->flags($names->slice($query->offset(), $query->perPage)->values()), $names->count());
    }

    public function sortable(Columns $flag): array
    {
        return [$flag->id];
    }

    public function isSearchable(): bool
    {
        return true;
    }

    public function find(string $key): ?Flag
    {
        $name = array_find(Feature::defined(), fn (string $name): bool => Flag::idOf($name) === $key);

        return $name === null ? null : $this->flags(collect([$name]))->first();
    }

    public function exists(string $key): bool
    {
        return array_any(Feature::defined(), fn (string $name): bool => Flag::idOf($name) === $key);
    }

    /**
     * @param  Collection<int, string>  $names
     * @return Collection<int, Flag>
     */
    private function flags(Collection $names): Collection
    {
        $counts = $this->store->counts($names->all());

        return $names->map(fn (string $name): Flag => $this->flag($name, $counts === null ? null : $counts[$name] ?? new Counts));
    }

    private function flag(string $name, ?Counts $counts): Flag
    {
        $labels = $this->holders->labels($name);
        $hasApplication = $this->holders->acceptsApplication($name);
        $state = $counts === null ? FlagState::Unknown : FlagState::together($counts);

        $told = $state === FlagState::Other ? null : $counts;

        return new Flag([
            'id' => Flag::idOf($name),
            'name' => $name,
            'scopes' => $hasApplication ? [...$labels, __('The whole application')] : $labels,
            'state' => $state,
            'on' => $told?->on,
            'off' => $told?->off,
            'has_holders' => $labels !== [],
            'has_application' => $hasApplication,
            'is_changeable' => $this->store->isKept() && $state !== FlagState::Other && ($labels !== [] || $hasApplication),
        ]);
    }
}
