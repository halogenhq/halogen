<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Halogen\Action\Definition;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

final class TurnOn extends SwitchApplication
{
    public function definition(Definition $action): Definition
    {
        return parent::definition($action)->pastLabel(__('Turned on'))->icon(Icon::ToggleRight)->color(Color::Primary);
    }

    protected function state(): FlagState
    {
        return FlagState::On;
    }

    protected function verb(): string
    {
        return __('Turn on');
    }
}
