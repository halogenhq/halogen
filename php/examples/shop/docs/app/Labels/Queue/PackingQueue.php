<?php

declare(strict_types=1);

namespace Docs\Labels\Queue;

// #region resources/labels-and-urls/7
use App\Enums\OrderStatus;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Columns;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;

/** The orders paid for and waiting to be packed, which no order starts in. */
#[Slug('packing-queue')]
final class PackingQueue extends OrderResource
{
    public function pluralModelLabel(): string
    {
        return 'orders to pack';
    }

    public function navigationLabel(): string
    {
        return 'Packing queue';
    }

    public function hasCreatePage(): bool
    {
        return false;
    }

    public function query(Builder $query): Builder
    {
        return $query->where('status', OrderStatus::Processing);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->sortable()->searchable(),
        ]);
    }
}
// #endregion resources/labels-and-urls/7
