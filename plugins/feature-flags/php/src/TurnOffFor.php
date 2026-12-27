<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Halogen\Action\Definition;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

final class TurnOffFor extends SwitchFor
{
    public function definition(Definition $action): Definition
    {
        return parent::definition($action)->label(__('Turn off for…'))->pastLabel(__('Turned off'))->icon(Icon::ToggleLeft)->color(Color::Gray)
            ->modalHeadingUsing(fn (Flag $flag): string => __('Turn off')." {$flag->name}")
            ->modalSubmitActionLabel(__('Turn off'));
    }

    protected function state(): FlagState
    {
        return FlagState::Off;
    }
}
