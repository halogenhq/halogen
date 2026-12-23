<?php

declare(strict_types=1);

namespace App\Admin;

use App\Admin\Widgets\AgendaOverview;
use App\Models\AgendaItem;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Action\ExportAction;
use Halogen\Action\Page;
use Halogen\Action\ViewAction;
use Halogen\Ai\AiAccess;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Export\Exporter;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Form\TimePicker;
use Halogen\Form\Toggle;
use Halogen\HasNavigationBadge;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;
use Halogen\Table\IconColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/**
 * The slots of a meetup's programme, which its Agenda page lists under it. The meetup's form writes the same slots in order.
 *
 * @extends \Halogen\Resource<AgendaItem>
 */
final class AgendaItemResource extends Resource implements HasNavigationBadge
{
    protected string $model = AgendaItem::class;

    public function parentRelationship(Columns $item): Relation
    {
        return $item->meetup;
    }

    public function recordTitle(Columns $item): Column
    {
        return $item->title;
    }

    public function isScopedToTenant(): bool
    {
        return false;
    }

    public function navigationLabel(): string
    {
        return __('Agenda');
    }

    public function navigationIcon(): Icon
    {
        return Icon::ListOrdered;
    }

    /** The slots that no speaker has agreed to yet, which the editors chase before the programme goes to print. */
    public function navigationBadge(): ?NavigationBadge
    {
        $unconfirmed = $this->scopedQuery()->where('confirmed', false)->count();

        return $unconfirmed === 0 ? null : new NavigationBadge((string) $unconfirmed, color: Color::Warning);
    }

    public function ai(Columns $item): AiAccess
    {
        return AiAccess::read();
    }

    /** The venue's screen shows the programme. */
    public function api(Columns $item): ApiAccess
    {
        return ApiAccess::read();
    }

    public function form(Columns $item): Form
    {
        return Form::make([
            TextInput::make($item->title)->required()->maxLength(255)->columnSpanFull(),
            TimePicker::make($item->starts_at)->required()->minutesStep(5),
            TextInput::make($item->minutes)->minValue(5)->maxValue(240),
            Toggle::make($item->confirmed)->helperText(__('Agreed with its speaker: it can move, but not go.')),
        ])->columns(2);
    }

    public function table(Columns $item): Table
    {
        return Table::make([
            TextColumn::make($item->position)->label('#'),
            TextColumn::make($item->title)->searchable(),
            TextColumn::make($item->starts_at)->time(),
            TextColumn::make($item->minutes)->numeric(0),
            IconColumn::boolean($item->confirmed),
        ])
            ->defaultSort($item->position)
            ->recordActions([ViewAction::make(), EditAction::make(), DeleteAction::make()])
            // The editors clear the slots that fell through in one go, and the policy keeps each confirmed one.
            ->toolbarActions([ExportAction::make()->label(__('Export the programme'))->icon(Icon::Printer), DeleteBulkAction::make()]);
    }

    /** The programme that the venue prints. */
    public function export(Columns $item): Exporter
    {
        return Exporter::make();
    }

    public function headerWidgets(): array
    {
        return [AgendaOverview::make()->on(Page::Index)];
    }
}
