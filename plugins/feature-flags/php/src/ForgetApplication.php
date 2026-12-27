<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Halogen\Action\Definition;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

/** For a flag that records have values of too. */
final class ForgetApplication extends SwitchApplication
{
    public function definition(Definition $action): Definition
    {
        return parent::definition($action)->label(__('Forget for the whole application'))->pastLabel(__('Forgotten'))->icon(Icon::Eraser)->color(Color::Danger)->destructive();
    }

    protected function state(): ?FlagState
    {
        return null;
    }

    protected function verb(): string
    {
        return __('Forget');
    }

    protected function suits(Flag $flag): bool
    {
        return $flag->has_holders;
    }
}
