<?php

declare(strict_types=1);

namespace App\Stores;

use App\Models\RateCard;
use Halogen\Eloquent\Columns;
use Halogen\Stores\FindsRecords;
use Halogen\Stores\RecordStore;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Illuminate\Support\Collection;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Str;
use SortDirection;

/**
 * The rate cards of the carriers that the shop has a contract with.
 *
 * @extends RecordStore<RateCard>
 *
 * @implements FindsRecords<RateCard>
 */
final class RateCards extends RecordStore implements FindsRecords
{
    protected string $model = RateCard::class;

    public function records(SourceQuery $query): SourcePage
    {
        $order = [];
        foreach ($query->sort as $column => $direction) {
            $order[] = [$column, $direction === SortDirection::Descending ? 'desc' : 'asc'];
        }
        $cards = $this->cards()
            ->filter(fn (RateCard $card): bool => $query->search === null || Str::contains($card->service, $query->search, ignoreCase: true))
            ->sortBy($order);

        return new SourcePage($cards->slice($query->offset(), $query->perPage), total: $cards->count());
    }

    public function sortable(Columns $card): array
    {
        return [$card->service, $card->zone];
    }

    public function isSearchable(): bool
    {
        return true;
    }

    public function find(string $key): ?RateCard
    {
        return $this->cards()->firstWhere('service', $key);
    }

    /** @return Collection<int, RateCard> */
    private function cards(): Collection
    {
        /** @var list<array{service: string, zone: string, contract: bool}> $rates */
        $rates = Http::get('https://shipping.example.com/rates')->throw()->json();

        return (new Collection($rates))->where('contract', true)
            ->map(fn (array $rate): RateCard => (new RateCard)->forceFill(['service' => $rate['service'], 'zone' => $rate['zone']]))->values();
    }
}
