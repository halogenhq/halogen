<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Halogen\Attributes\Slug;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Laravel\Pennant\Feature;
use SortDirection;

/**
 * The table of a flag's page, which has no place in the sidebar.
 *
 * @extends \Halogen\Resource<StoredValue>
 */
#[Slug('feature-flag-values')]
final class StoredValueResource extends Resource
{
    protected string $model = StoredValue::class;

    protected ?string $recordStore = StoredValues::class;

    public function modelLabel(): string
    {
        return __('stored value');
    }

    public function pluralModelLabel(): string
    {
        return __('stored values');
    }

    public function hasNavigation(): bool
    {
        return false;
    }

    public function hasCreatePage(): bool
    {
        return false;
    }

    public function hasEditPage(): bool
    {
        return false;
    }

    public function hasViewPage(): bool
    {
        return false;
    }

    public function recordTitle(Columns $value): Column
    {
        return $value->holder;
    }

    public function form(Columns $value): Form
    {
        return Form::make([]);
    }

    public function table(Columns $value): Table
    {
        return Table::make([
            TextColumn::make($value->holder)->label(__('For'))->searchable()->urlUsing(fn (StoredValue $one): ?string => $one->holder_url),
            TextColumn::make($value->flag)->label(__('Flag')),
            TextColumn::enum($value->state)->label(__('State'))->badge()->descriptionUsing(fn (StoredValue $one): ?string => $one->value),
            TextColumn::make($value->updated_at)->label(__('Changed'))->since()->sortable(),
        ])
            ->defaultSort($value->updated_at, SortDirection::Descending)
            ->filters([
                SelectFilter::make($value->flag)->label(__('Flag'))->optionsUsing(fn (): array => array_combine(Feature::defined(), Feature::defined())),
                SelectFilter::make($value->state)->label(__('State'))->options([
                    FlagState::On->value => FlagState::On->label(),
                    FlagState::Off->value => FlagState::Off->label(),
                    FlagState::Other->value => FlagState::Other->label(),
                ]),
            ])
            ->recordActions([TurnValueOn::class, TurnValueOff::class, ForgetValue::class])
            ->emptyStateHeading(__('No stored values'))
            ->emptyStateDescription(__('The flag\'s rule decides at the first check, and its answer shows here.'))
            ->emptyStateIcon(Icon::Flag)
            ->paginated([10, 25, 50]);
    }
}
