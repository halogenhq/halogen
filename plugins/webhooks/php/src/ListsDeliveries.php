<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Halogen\Eloquent\Columns;
use Halogen\Table\TextColumn;

/** The columns that the deliveries have on their own page and on their webhook's. */
trait ListsDeliveries
{
    /** @param Columns<Delivery> $delivery */
    private function eventColumn(Columns $delivery): TextColumn
    {
        return TextColumn::make($delivery->event)->label(__('Event'))->descriptionUsing(fn (Delivery $delivery): ?string => $this->plugin->labelOf($delivery->event));
    }

    /**
     * @param  Columns<Delivery>  $delivery
     * @return list<TextColumn>
     */
    private function outcomeColumns(Columns $delivery): array
    {
        return [
            TextColumn::enum($delivery->status)->label(__('Status'))->badge(),
            TextColumn::make($delivery->response_status)->label(__('Answer'))->placeholder(__('None')),
            TextColumn::make($delivery->attempts)->label(__('Attempts')),
            TextColumn::make($delivery->created_at)->label(__('Time'))->since()->dateTooltip()->sortable(),
        ];
    }
}
