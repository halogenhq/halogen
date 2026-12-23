<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Agenda;

use Halogen\Action\SaveSectionAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\Callout;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Grid;
use Halogen\Form\Section;
use Halogen\Form\Select;
use Halogen\Form\Tab;
use Halogen\Form\Tabs;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Table\DateFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

use function Halogen\Form\field;

/** @extends resource<Talk> */
final class TalkResource extends Resource
{
    protected string $model = Talk::class;

    public function form(Columns $talk): Form
    {
        $isRemote = field($talk->is_remote)->isTrue();

        return Form::make([
            Tabs::make([
                Tab::make('Talk')->schema([
                    TextInput::make($talk->title)->required(),
                    Toggle::make($talk->is_remote),
                    Section::make('Place')->hiddenWhen($isRemote)->schema([Grid::make()->schema([TextInput::make($talk->room)->required()])]),
                    Section::make('Stream')->visibleWhen($isRemote)->schema([
                        TextInput::make($talk->link)->required()->url()->visibleWhen(field($talk->title)->filled()),
                    ]),
                    Select::enum($talk->level),
                    DateTimePicker::make($talk->starts_at)->minutesStep(30),
                ]),
                Tab::make('Money')->visibleFor('pay')->schema([
                    TextInput::make($talk->fee)->required()->integer()->minValue(1),
                    Section::make('Sponsor')->visibleFor('sponsor')->schema([TextInput::make($talk->sponsor)->required()]),
                ]),
            ]),
            Section::make('Review')->hiddenOn(Operation::Create)->headerActions([Praise::class])->footerActions([SaveSectionAction::make()])->schema([TextInput::make($talk->review)->required()]),
            Callout::make('Sponsored')->visibleFor('sponsor')->footerActions([Thank::class]),
            Callout::make('Fees')->controlActions([Waive::class]),
        ]);
    }

    public function table(Columns $talk): Table
    {
        return Table::make([TextColumn::make($talk->title), TextColumn::make($talk->level)->badge(), TextColumn::make($talk->starts_at)->dateTime()])->filters([DateFilter::make($talk->starts_at)])->recordActions([Plan::class]);
    }
}
