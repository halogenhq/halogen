<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Agenda;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Halogen\Form\Section;
use Halogen\Form\Step;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Form\Wizard;
use Halogen\Schema\Operation;
use Illuminate\Database\Eloquent\Model;

use function Halogen\Form\field;

/** @extends Action<Talk, PlanInput> */
final class Plan extends Action
{
    protected string $model = Talk::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(PlanInput::class, fn (Columns $input): array => [
            Wizard::make([
                Step::make('Subject')->schema([TextInput::make($input->title)->required(), Toggle::make($input->is_remote)])
                    ->afterValidation(fn (FormState $state) => $state->set($input->room, "{$state->get($input->title)} room")->set($input->fee, 5)),
                Step::make('Place')->schema([
                    Section::make('Room')->hiddenWhen(field($input->is_remote)->isTrue())->schema([TextInput::make($input->room)->required()]),
                    Section::make('Stream')->visibleWhen(field($input->is_remote)->isTrue())->schema([TextInput::make($input->link)->required()->url()]),
                ]),
                Step::make('Money')->visibleFor('sponsor')->schema([TextInput::make($input->fee)->required()]),
            ]),
            Section::make('On another page')->hiddenOn(Operation::Create)->schema([]),
        ]);
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->forceFill(array_filter((array) $input, fn (mixed $value): bool => $value !== null))->save();

        return ActionResult::success('Planned.');
    }
}
