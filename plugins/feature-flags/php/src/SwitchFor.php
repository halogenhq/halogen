<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Halogen\Action\Action;
use Halogen\Action\ActionChange;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\Select;
use Illuminate\Validation\ValidationException;
use Laravel\Pennant\Feature;

/**
 * Stores a value of the flag for the record that the user picks.
 *
 * @extends Action<Flag, PickedInput>
 */
abstract class SwitchFor extends Action
{
    public function __construct(private readonly Holders $holders, private readonly StoredValues $values) {}

    abstract protected function state(): FlagState;

    final public function ability(): string
    {
        return 'manage';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->schema(PickedInput::class, fn (Columns $input): array => [
                Select::make($input->holder)->label(__('For'))->required()
                    ->searchResultsUsing($this->holders->search(...))
                    ->optionLabelsUsing($this->holders->titles(...)),
            ])
            ->modalDescription(__('This stores a value, so the flag\'s rule isn\'t asked for them any more.'))
            ->visibleUsing(fn (Flag $flag): bool => $flag->is_changeable && $flag->has_holders);
    }

    final public function handle(Flag $flag, PickedInput $input): ActionResult
    {
        $holder = $this->holders->picked($input->holder);
        $record = $holder === null ? null : $this->holders->record($holder);
        if ($holder === null || $record === null) {
            throw ValidationException::withMessages(['holder' => __('Pick one from the list.')]);
        }
        if (! $this->holders->accepts($flag->name, $holder->model)) {
            throw ValidationException::withMessages(['holder' => __('The flag is for: :scopes.', ['scopes' => implode(', ', $flag->scopes)])]);
        }
        $before = $this->values->of($flag->name, Feature::serializeScope($record));
        Feature::for($record)->activate($flag->name, $this->state() === FlagState::On);
        $this->changed(ActionChange::make('value', $holder->link->title, $before?->label(), $this->state()->label()));

        $said = ['flag' => $flag->name, 'holder' => $holder->link->title];

        return ActionResult::success($this->state() === FlagState::On ? __(':flag is on for :holder.', $said) : __(':flag is off for :holder.', $said));
    }
}
