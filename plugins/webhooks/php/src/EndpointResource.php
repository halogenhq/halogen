<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\Page;
use Halogen\Action\ViewAction;
use Halogen\Attributes\Navigation;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\CheckboxList;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\HasNavigationBadge;
use Halogen\RedirectPage;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;
use Halogen\Schema\PageHeading;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** @extends \Halogen\Resource<Endpoint> */
#[Navigation(icon: Icon::Webhook, sort: 1)]
#[Slug('webhooks')]
final class EndpointResource extends Resource implements HasNavigationBadge
{
    use PlacedByPlugin;

    protected string $model = Endpoint::class;

    public function modelLabel(): string
    {
        return __('webhook');
    }

    public function pluralModelLabel(): string
    {
        return __('webhooks');
    }

    public function navigationLabel(): string
    {
        return __('Webhooks');
    }

    public function navigationBadge(): ?NavigationBadge
    {
        $count = $this->query(Endpoint::query())->where('is_active', false)->whereNotNull('disabled_at')->count();

        return $count === 0 ? null : new NavigationBadge((string) $count, Color::Danger);
    }

    /** `query()` keeps the tenant's. */
    public function isScopedToTenant(): bool
    {
        return false;
    }

    public function query(Builder $query): Builder
    {
        return $query->where('tenant', Tenants::current());
    }

    public function recordTitle(Columns $webhook): Column
    {
        return $webhook->name;
    }

    public function recordHeading(Page $page, Model $record): ?PageHeading
    {
        if ($page !== Page::View || $record->status() !== EndpointStatus::Failing) {
            return null;
        }

        return new PageHeading(subheading: __("Turned off :when, after :count deliveries in a row failed. Its events aren't kept while it's off.", [
            'when' => $record->disabled_at?->diffForHumans(), 'count' => $record->failures,
        ]));
    }

    public function form(Columns $webhook): Form
    {
        return Form::make([
            TextInput::make($webhook->name)->label(__('Name'))->required()->maxLength(255),
            TextInput::make($webhook->url)->label(__('Address'))->url()->required()->maxLength(2048)->placeholder('https://example.com/webhooks')
                ->rules([new PublicAddress($this->plugin->privateHosts)]),
            CheckboxList::related($webhook->input('event_names'), new EndpointEvents($this->plugin))->label(__('Events'))->required()->bulkToggleable()->columnSpanFull(),
            Toggle::make($webhook->is_active)->label(__('On'))->default(true)->helperText(__("While it's off, its events aren't kept and aren't sent later.")),
        ]);
    }

    public function table(Columns $webhook): Table
    {
        return Table::make([
            TextColumn::make($webhook->name)->label(__('Name'))->searchable()->sortable(),
            TextColumn::make($webhook->url)->label(__('Address'))->searchable(),
            TextColumn::make($webhook->events)->label(__('Events'))->badge()->list()->limitList(3),
            TextColumn::computed('status', fn (Endpoint $webhook): string => $webhook->status()->value)
                ->label(__('Status'))->badge()->labels(EndpointStatus::labels())->colors(EndpointStatus::colors()),
            TextColumn::max($webhook->deliveries->created_at)->label(__('Last delivery'))->since()->placeholder(__('None yet')),
        ])
            ->filters([TernaryFilter::make($webhook->is_active)->label(__('On'))])
            ->defaultSort($webhook->name)
            ->recordActions([ViewAction::make(), EditAction::make(), DeleteAction::make()])
            ->emptyStateHeading(__('No webhooks'))
            ->emptyStateDescription(__('Add one to tell another system when something happens here.'))
            ->emptyStateIcon(Icon::Webhook);
    }

    public function infolist(Columns $webhook): Infolist
    {
        return Infolist::make([
            TextEntry::make($webhook->name)->label(__('Name')),
            TextEntry::make($webhook->url)->label(__('Address'))->copyable(),
            TextEntry::computed('status', fn (Endpoint $webhook): string => $webhook->status()->value)
                ->label(__('Status'))->badge()->labels(EndpointStatus::labels())->colors(EndpointStatus::colors()),
            TextEntry::make($webhook->events)->label(__('Events'))->badge(),
        ]);
    }

    public function viewHeaderActions(Columns $webhook): array
    {
        return [SendTest::class, ShowSecret::class, ChangeSecret::class, EditAction::make(), DeleteAction::make()];
    }

    public function relationManagers(): array
    {
        return [Deliveries::class];
    }

    public function beforeCreate(Model $record): void
    {
        $record->tenant = Tenants::current();
        $record->events = [];
        $record->secret = ChangeSecret::newSecret();
    }

    /** Who turns the webhook on again starts its count of failures afresh. */
    public function afterSave(Model $record): void
    {
        if ($record->is_active && $record->disabled_at !== null) {
            $record->update(['failures' => 0, 'failing_since' => null, 'disabled_at' => null]);
        }
    }

    public function createPageRedirect(Model $record): RedirectPage
    {
        return RedirectPage::View;
    }
}
