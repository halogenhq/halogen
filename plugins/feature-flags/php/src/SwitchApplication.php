<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Halogen\Action\Action;
use Halogen\Action\ActionChange;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Laravel\Pennant\Feature;
use Laravel\Pennant\GlobalScope;

/**
 * Stores a value of the flag for the whole application, or forgets it.
 *
 * @extends Action<Flag>
 */
abstract class SwitchApplication extends Action
{
    public function __construct(private readonly StoredValues $values) {}

    /** What to store, or null to forget what is stored. */
    abstract protected function state(): ?FlagState;

    abstract protected function verb(): string;

    final public function ability(): string
    {
        return 'manage';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label($this->verb())
            ->requiresConfirmation()
            ->modalHeadingUsing(fn (Flag $flag): string => "{$this->verb()} {$flag->name}")
            ->modalDescriptionUsing(fn (Flag $flag): string => match (true) {
                $this->state() === null => __('The flag\'s rule decides again at the next check.'),
                $flag->has_holders => __('Only code that checks the flag for the whole application reads this. Everyone else keeps their own value.'),
                default => __('This is for everyone who uses the application.'),
            })
            ->visibleUsing(fn (Flag $flag): bool => $flag->is_changeable && $flag->has_application && $this->suits($flag));
    }

    /** A flag that is for records too has a state of theirs, which says nothing of the application's. */
    protected function suits(Flag $flag): bool
    {
        return ! $flag->has_holders && $flag->state !== $this->state();
    }

    final public function handle(Flag $flag): ActionResult
    {
        $before = $this->values->of($flag->name, Feature::serializeScope(new GlobalScope));
        $this->state() === null ? Feature::globally()->forget($flag->name) : Feature::globally()->activate($flag->name, $this->state() === FlagState::On);
        $this->changed(ActionChange::make('value', __('The whole application'), $before?->label(), $this->state()?->label()));

        return ActionResult::success(match ($this->state()) {
            FlagState::On => __(':flag is on.', ['flag' => $flag->name]),
            FlagState::Off => __(':flag is off.', ['flag' => $flag->name]),
            default => __('The value is forgotten.'),
        });
    }
}
