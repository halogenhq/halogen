<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Halogen\Action\ViewAction;
use Halogen\Ai\AiAccess;
use Halogen\Attributes\Navigation;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Columns;
use Halogen\Entries\CodeEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\TableColumn;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Schema\Language;
use Halogen\Table\DateFilter;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;
use SortDirection;

/** @extends \Halogen\Resource<Delivery> */
#[Navigation(icon: Icon::Send, sort: 8)]
#[Slug('webhook-deliveries')]
final class DeliveryResource extends Resource
{
    use ListsDeliveries, PlacedByPlugin;

    protected string $model = Delivery::class;

    public function modelLabel(): string
    {
        return __('delivery');
    }

    public function pluralModelLabel(): string
    {
        return __('deliveries');
    }

    public function navigationLabel(): string
    {
        return __('Deliveries');
    }

    public function isScopedToTenant(): bool
    {
        return false;
    }

    public function query(Builder $query): Builder
    {
        return $query->whereHas('endpoint', fn (Builder $webhooks): Builder => $webhooks->where('tenant', Tenants::current()));
    }

    public function recordTitleUsing(Model $record): string
    {
        return $this->plugin->labelOf($record->event) ?? $record->event;
    }

    public function hasCreatePage(): bool
    {
        return false;
    }

    public function hasEditPage(): bool
    {
        return false;
    }

    /** What a call carries is a customer's as often as not, so no model reads it. */
    public function ai(Columns $delivery): AiAccess
    {
        return AiAccess::none();
    }

    public function form(Columns $delivery): Form
    {
        return Form::make([]);
    }

    public function table(Columns $delivery): Table
    {
        return Table::make([
            $this->eventColumn($delivery),
            TextColumn::relationship($delivery->endpoint->name)->label(__('Webhook')),
            ...$this->outcomeColumns($delivery),
        ])
            ->filters([
                SelectFilter::relationship($delivery->endpoint->name)->label(__('Webhook')),
                SelectFilter::make($delivery->event)->label(__('Event'))
                    ->options([...array_map(fn (string $event): string => $event::webhookLabel(), $this->plugin->events), Webhooks::TEST => __('A test')]),
                SelectFilter::enum($delivery->status)->label(__('Status')),
                DateFilter::make($delivery->created_at)->label(__('Time')),
            ])
            ->searchable([$delivery->id])
            // Text that isn't an ID finds nothing.
            ->searchUsing(fn (Builder $deliveries, string $search): Builder => Str::isUuid($search) ? $deliveries->whereKey($search) : $deliveries->whereRaw('1 = 0'))
            ->searchPlaceholder(__('Search by delivery ID'))
            ->defaultSort($delivery->created_at, SortDirection::Descending)
            ->recordActions([ViewAction::make(), SendAgain::class])
            ->toolbarActions([SendSelectedAgain::class])
            ->poll(10)
            ->emptyStateHeading(__('No deliveries'))
            ->emptyStateDescription(__('An event that a webhook asked for shows here once it happens.'))
            ->emptyStateIcon(Icon::Send)
            ->paginated([25, 50, 100]);
    }

    public function infolist(Columns $delivery): Infolist
    {
        return Infolist::make([
            TextEntry::make($delivery->event)->label(__('Event')),
            TextEntry::relationship($delivery->endpoint->name)->label(__('Webhook')),
            TextEntry::enum($delivery->status)->label(__('Status'))->badge(),
            TextEntry::make($delivery->created_at)->label(__('Time'))->dateTime(),
            TextEntry::make($delivery->id)->label(__('Delivery ID'))->copyable(),
            CodeEntry::make($delivery->payload)->label(__('Body'))->language(Language::Json)->copyable()->columnSpanFull(),
            RepeatableEntry::relationship($delivery->tries)->label(__('Attempts'))->placeholder(__('None yet'))
                ->schema(DeliveryAttempt::class, fn (Columns $attempt): array => [
                    TextEntry::make($attempt->number),
                    TextEntry::make($attempt->created_at)->dateTime(),
                    TextEntry::make($attempt->duration_ms)->suffix(' ms'),
                    TextEntry::make($attempt->response_status)->placeholder(__('None')),
                    TextEntry::make($attempt->error)->placeholder(__('None')),
                    TextEntry::make($attempt->response_body)->placeholder(__('Empty')),
                ])
                ->table(array_map(TableColumn::make(...), [__('Attempt'), __('Time'), __('Duration'), __('Answer'), __('Error'), __('Start of the answer')]))
                ->columnSpanFull(),
        ]);
    }

    public function viewHeaderActions(Columns $delivery): array
    {
        return [SendAgain::class];
    }
}
