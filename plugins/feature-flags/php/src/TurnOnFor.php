<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Halogen\Action\Definition;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

final class TurnOnFor extends SwitchFor
{
    public function definition(Definition $action): Definition
    {
        return parent::definition($action)->label(__('Turn on for…'))->pastLabel(__('Turned on'))->icon(Icon::ToggleRight)->color(Color::Primary)
            ->modalHeadingUsing(fn (Flag $flag): string => __('Turn on')." {$flag->name}")
            ->modalSubmitActionLabel(__('Turn on'));
    }

    protected function state(): FlagState
    {
        return FlagState::On;
    }
}
