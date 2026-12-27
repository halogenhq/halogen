<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Halogen\Action\Action;
use Halogen\Action\ActionChange;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Laravel\Pennant\Feature;

/**
 * Changes every value that is stored of the flag, or forgets them. Pennant leaves whoever hasn't checked it to its rule.
 *
 * @extends Action<Flag>
 */
abstract class SwitchStored extends Action
{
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
            ->label(__(':action for all stored', ['action' => $this->verb()]))
            ->requiresConfirmation()
            ->modalHeadingUsing(fn (Flag $flag): string => "{$this->verb()} {$flag->name}")
            ->modalDescriptionUsing(fn (Flag $flag): string => implode(' ', array_filter([
                $flag->stored() === null ? null : __('Stored values: :count.', ['count' => $flag->stored()]),
                $this->state() === null ? __('The flag\'s rule decides again at the next check.') : __('Anyone who hasn\'t been checked yet still gets the flag\'s rule.'),
            ])))
            ->visibleUsing(fn (Flag $flag): bool => $flag->is_changeable && $flag->has_holders && match ($this->state()) {
                FlagState::On => $flag->off !== 0,
                FlagState::Off => $flag->on !== 0,
                default => $flag->stored() !== 0,
            });
    }

    final public function handle(Flag $flag): ActionResult
    {
        match ($this->state()) {
            FlagState::On => Feature::activateForEveryone($flag->name),
            FlagState::Off => Feature::deactivateForEveryone($flag->name),
            default => Feature::purge($flag->name),
        };
        if ($flag->stored() !== null) {
            $this->changed(ActionChange::make('on', FlagState::On->label(), $flag->on, $this->state() === FlagState::On ? $flag->stored() : 0));
            $this->changed(ActionChange::make('off', FlagState::Off->label(), $flag->off, $this->state() === FlagState::Off ? $flag->stored() : 0));
        }

        return ActionResult::success(match ($this->state()) {
            FlagState::On => __(':flag is on for all stored.', ['flag' => $flag->name]),
            FlagState::Off => __(':flag is off for all stored.', ['flag' => $flag->name]),
            default => __('The values are forgotten.'),
        });
    }
}
