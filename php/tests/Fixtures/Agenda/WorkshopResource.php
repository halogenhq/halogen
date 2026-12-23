<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Agenda;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\FormState;
use Halogen\Form\Section;
use Halogen\Form\Step;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Form\Wizard;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Validation\ValidationException;

use function Halogen\Form\field;

/** @extends resource<Talk> */
final class WorkshopResource extends Resource
{
    protected string $model = Talk::class;

    public function slug(): string
    {
        return 'workshops';
    }

    public function form(Columns $talk): Form
    {
        return Form::make([
            Wizard::make([
                Step::make('Subject')->schema([
                    TextInput::make($talk->title)->required(),
                    Toggle::make($talk->is_remote),
                    Section::make('Stream')->visibleWhen(field($talk->is_remote)->isTrue())->schema([TextInput::make($talk->link)->required()]),
                ])->afterValidation(function (FormState $state) use ($talk): void {
                    if ($state->get($talk->title) === 'Closed') {
                        throw ValidationException::withMessages(['title' => 'No room is left for this one.']);
                    }
                    $state->set($talk->room, 'Main hall')->set($talk->capacity, $state->get($talk->is_remote) === true ? 500 : 40);
                }),
                Step::make('Place')->schema([TextInput::make($talk->room)->required(), TextInput::make($talk->capacity)->required()->integer()]),
            ])->skippableOn(Operation::Edit),
        ]);
    }

    public function table(Columns $talk): Table
    {
        return Table::make([TextColumn::make($talk->title)]);
    }
}
