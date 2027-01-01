<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\RelationManager;
use Halogen\Schema\Icon;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use SortDirection;

/** @extends RelationManager<Endpoint, Delivery> */
final class Deliveries extends RelationManager
{
    use ListsDeliveries;

    public function __construct(private readonly Webhooks $plugin) {}

    public function title(): string
    {
        return __('Deliveries');
    }

    public function relationship(Columns $webhook): Relation
    {
        return $webhook->deliveries;
    }

    public function form(Columns $delivery): Form
    {
        return Form::make([]);
    }

    public function table(Columns $delivery): Table
    {
        return Table::make([$this->eventColumn($delivery), ...$this->outcomeColumns($delivery)])
            ->filters([SelectFilter::enum($delivery->status)->label(__('Status'))])
            ->defaultSort($delivery->created_at, SortDirection::Descending)
            ->recordUrlUsing(fn (Delivery $delivery): string => DeliveryResource::viewUrl($delivery))
            ->recordActions([SendAgain::class])
            ->toolbarActions([])
            ->poll(10)
            ->emptyStateHeading(__('No deliveries'))
            ->emptyStateDescription(__('Send a test, or wait for one of its events.'))
            ->emptyStateIcon(Icon::Send);
    }

    public function headerActions(Columns $delivery): array
    {
        return [];
    }
}
