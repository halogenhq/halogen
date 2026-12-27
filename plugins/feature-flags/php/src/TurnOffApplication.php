<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Halogen\Action\Definition;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

/** For a flag that records have values of too. */
final class TurnOffApplication extends SwitchApplication
{
    public function definition(Definition $action): Definition
    {
        return parent::definition($action)->label(__(':action for the whole application', ['action' => $this->verb()]))->pastLabel(__('Turned off'))->icon(Icon::ToggleLeft)->color(Color::Gray);
    }

    protected function state(): FlagState
    {
        return FlagState::Off;
    }

    protected function verb(): string
    {
        return __('Turn off');
    }

    protected function suits(Flag $flag): bool
    {
        return $flag->has_holders;
    }
}
