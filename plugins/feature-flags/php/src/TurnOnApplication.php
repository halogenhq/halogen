<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Halogen\Action\Definition;
use Halogen\Schema\Icon;

/** For a flag that records have values of too. */
final class TurnOnApplication extends SwitchApplication
{
    public function definition(Definition $action): Definition
    {
        return parent::definition($action)->label(__(':action for the whole application', ['action' => $this->verb()]))->pastLabel(__('Turned on'))->icon(Icon::ToggleRight);
    }

    protected function state(): FlagState
    {
        return FlagState::On;
    }

    protected function verb(): string
    {
        return __('Turn on');
    }

    protected function suits(Flag $flag): bool
    {
        return $flag->has_holders;
    }
}
