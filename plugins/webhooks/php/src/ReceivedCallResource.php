<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Halogen\Action\ViewAction;
use Halogen\Ai\AiAccess;
use Halogen\Attributes\Navigation;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\CodeEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\KeyValueEntry;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Schema\Language;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use SortDirection;

/** @extends \Halogen\Resource<ReceivedCall> */
#[Navigation(icon: Icon::Inbox, sort: 9)]
#[Slug('received-webhooks')]
final class ReceivedCallResource extends Resource
{
    use PlacedByPlugin;

    protected string $model = ReceivedCall::class;

    protected ?string $recordStore = ReceivedCalls::class;

    public function modelLabel(): string
    {
        return __('received call');
    }

    public function pluralModelLabel(): string
    {
        return __('received calls');
    }

    public function navigationLabel(): string
    {
        return __('Received calls');
    }

    public function isScopedToTenant(): bool
    {
        return false;
    }

    public function recordTitle(Columns $call): Column
    {
        return $call->sender;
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
    public function ai(Columns $call): AiAccess
    {
        return AiAccess::none();
    }

    public function form(Columns $call): Form
    {
        return Form::make([]);
    }

    public function table(Columns $call): Table
    {
        return Table::make([
            TextColumn::make($call->sender)->label(__('Sender')),
            TextColumn::make($call->event)->label(__('Event'))->placeholder(__('Unnamed')),
            TextColumn::enum($call->status)->label(__('Status'))->badge(),
            TextColumn::make($call->created_at)->label(__('Time'))->since()->dateTooltip()->sortable(),
        ])
            ->filters([
                SelectFilter::make($call->name)->label(__('Sender'))->options(array_map(fn (Sender $sender): string => __($sender->label), $this->plugin->senders)),
                SelectFilter::enum($call->status)->label(__('Status')),
            ])
            ->defaultSort($call->created_at, SortDirection::Descending)
            // The source looks in the senders' places, so the list has a search where a sender names one.
            ->searchable(array_any($this->plugin->senders, fn (Sender $sender): bool => $sender->searchableAt !== []) ? [$call->sender] : [])
            ->searchPlaceholder(__('Search what the calls carry'))
            ->recordActions([ViewAction::make(), ProcessAgain::class])
            ->toolbarActions([ProcessSelectedAgain::class])
            ->emptyStateHeading(__('No received calls'))
            ->emptyStateDescription(__('A call from a sender shows here as soon as your application stores it.'))
            ->emptyStateIcon(Icon::Inbox)
            ->paginated([25, 50, 100]);
    }

    public function infolist(Columns $call): Infolist
    {
        return Infolist::make([
            TextEntry::make($call->sender)->label(__('Sender')),
            TextEntry::make($call->event)->label(__('Event'))->placeholder(__('Unnamed')),
            TextEntry::enum($call->status)->label(__('Status'))->badge(),
            TextEntry::make($call->created_at)->label(__('Time'))->dateTime(),
            TextEntry::make($call->error)->label(__('Error'))->placeholder(__('None'))->columnSpanFull(),
            CodeEntry::make($call->payload)->label(__('Received'))->language(Language::Json)->copyable()->columnSpanFull(),
            KeyValueEntry::make($call->headers)->label(__('Headers'))->keyLabel(__('Header'))->valueLabel(__('Value'))->placeholder(__('None are stored'))->columnSpanFull(),
        ]);
    }

    public function viewHeaderActions(Columns $call): array
    {
        return [ProcessAgain::class];
    }
}
