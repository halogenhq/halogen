<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Halogen\Action\Definition;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

final class TurnOffStored extends SwitchStored
{
    public function definition(Definition $action): Definition
    {
        return parent::definition($action)->pastLabel(__('Turned off'))->icon(Icon::ToggleLeft)->color(Color::Gray);
    }

    protected function state(): FlagState
    {
        return FlagState::Off;
    }

    protected function verb(): string
    {
        return __('Turn off');
    }
}
