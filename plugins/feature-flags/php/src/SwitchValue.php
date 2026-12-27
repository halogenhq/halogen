<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Halogen\Action\Action;
use Halogen\Action\ActionChange;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Illuminate\Validation\ValidationException;
use Laravel\Pennant\Feature;
use Laravel\Pennant\GlobalScope;

/**
 * Changes one stored value, or forgets it.
 *
 * @extends Action<StoredValue>
 */
abstract class SwitchValue extends Action
{
    public function __construct(private readonly Holders $holders) {}

    /** What to store, or null to forget what is stored. */
    abstract protected function state(): ?FlagState;

    abstract protected function verb(): string;

    final public function ability(): string
    {
        return 'manage';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label($this->verb())
            ->requiresConfirmation()
            ->modalHeadingUsing(fn (StoredValue $value): string => "{$this->verb()} {$value->flag}")
            ->modalDescriptionUsing(fn (StoredValue $value): string => $this->state() === null
                ? __('For :holder, the flag\'s rule decides again at the next check.', ['holder' => $value->holder])
                : __('For :holder alone.', ['holder' => $value->holder]))
            ->visibleUsing(fn (StoredValue $value): bool => $value->is_changeable && $value->state !== $this->state());
    }

    final public function handle(StoredValue $value): ActionResult
    {
        $isApplication = $value->scope === Feature::serializeScope(new GlobalScope);
        $holder = $isApplication ? null : $this->holders->named(collect([$value->scope]))[$value->scope] ?? null;
        $scope = $isApplication ? new GlobalScope : ($holder === null ? null : $this->holders->record($holder));
        if ($scope === null) {
            throw ValidationException::withMessages(['holder' => __('The record is gone.')]);
        }
        $this->state() === null ? Feature::for($scope)->forget($value->flag) : Feature::for($scope)->activate($value->flag, $this->state() === FlagState::On);
        $this->changed(ActionChange::make('value', $value->flag, $value->state->label(), $this->state()?->label()));

        return ActionResult::success(match ($this->state()) {
            FlagState::On => __(':flag is on for :holder.', ['flag' => $value->flag, 'holder' => $value->holder]),
            FlagState::Off => __(':flag is off for :holder.', ['flag' => $value->flag, 'holder' => $value->holder]),
            default => __('The value is forgotten.'),
        });
    }
}
