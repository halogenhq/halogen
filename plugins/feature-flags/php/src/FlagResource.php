<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Halogen\Action\ActionGroup;
use Halogen\Action\Page;
use Halogen\Action\ViewAction;
use Halogen\Attributes\Navigation;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Schema\PageHeading;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

/** @extends \Halogen\Resource<Flag> */
#[Navigation(icon: Icon::Flag, sort: 6)]
#[Slug('feature-flags')]
final class FlagResource extends Resource
{
    protected string $model = Flag::class;

    protected ?string $recordStore = Flags::class;

    public function __construct(private readonly FeatureFlags $plugin, private readonly ValueStore $store) {}

    public function modelLabel(): string
    {
        return __('feature flag');
    }

    public function pluralModelLabel(): string
    {
        return __('feature flags');
    }

    public function navigationLabel(): string
    {
        return __('Feature flags');
    }

    public function navigationGroup(): ?string
    {
        if ($this->plugin->navigationGroup !== null || $this->plugin->cluster !== null) {
            return $this->plugin->navigationGroup;
        }

        return __('Operations');
    }

    public function cluster(): ?string
    {
        return $this->plugin->cluster;
    }

    public function recordTitle(Columns $flag): Column
    {
        return $flag->name;
    }

    public function hasCreatePage(): bool
    {
        return false;
    }

    public function hasEditPage(): bool
    {
        return false;
    }

    public function pageHeading(Page $page): ?PageHeading
    {
        $notice = $this->store->notice();

        return $notice === null ? null : new PageHeading(subheading: $notice);
    }

    public function recordHeading(Page $page, Model $record): ?PageHeading
    {
        $notice = match (true) {
            $record->state === FlagState::Other => trans()->string('Its values aren\'t on or off, so you can see them here and change them in code.'),
            ! $record->has_holders && ! $record->has_application => trans()->string('You can\'t change this flag here, because the plugin isn\'t told whom it\'s for.'),
            default => $this->store->notice(),
        };

        return $notice === null ? null : new PageHeading(subheading: $notice);
    }

    public function form(Columns $flag): Form
    {
        return Form::make([]);
    }

    public function table(Columns $flag): Table
    {
        return Table::make([
            TextColumn::make($flag->name)->label(__('Flag'))->searchable(),
            TextColumn::computed('scopes', fn (Flag $one): array => $one->scopes)->label(__('For'))->placeholder(__('Unknown')),
            TextColumn::make($flag->state)->label(__('State'))->badge(),
            TextColumn::make($flag->on)->label(__('On'))->numeric()->placeholder('–'),
            TextColumn::make($flag->off)->label(__('Off'))->numeric()->placeholder('–'),
        ])
            ->recordActions([ViewAction::make()])
            ->emptyStateHeading(__('No feature flags'))
            ->emptyStateDescription(__('A flag shows here once the application defines it.'))
            ->emptyStateIcon(Icon::Flag)
            ->paginated([25, 50, 100]);
    }

    public function infolist(Columns $flag): Infolist
    {
        return Infolist::make([
            TextEntry::make($flag->state)->label(__('State'))->badge(),
            TextEntry::computed('scopes', fn (Flag $one): array => $one->scopes)->label(__('For'))->placeholder(__('Unknown')),
            TextEntry::make($flag->on)->label(__('On'))->numeric()->placeholder('–'),
            TextEntry::make($flag->off)->label(__('Off'))->numeric()->placeholder('–'),
        ]);
    }

    public function viewHeaderActions(Columns $flag): array
    {
        return [
            TurnOnFor::class,
            TurnOffFor::class,
            TurnOn::class,
            TurnOff::class,
            Forget::class,
            ActionGroup::make([
                ActionGroup::make([TurnOnStored::class, TurnOffStored::class, ForgetStored::class]),
                ActionGroup::make([TurnOnApplication::class, TurnOffApplication::class, ForgetApplication::class]),
            ]),
        ];
    }

    public function footerWidgets(): array
    {
        return [ValuesOfFlag::make()->on(Page::View)];
    }
}
