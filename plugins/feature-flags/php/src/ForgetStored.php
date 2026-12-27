<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Halogen\Action\Definition;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

final class ForgetStored extends SwitchStored
{
    public function definition(Definition $action): Definition
    {
        return parent::definition($action)->label(__('Forget for all stored'))->pastLabel(__('Forgotten'))->icon(Icon::Eraser)->color(Color::Danger)->destructive();
    }

    protected function state(): ?FlagState
    {
        return null;
    }

    protected function verb(): string
    {
        return __('Forget');
    }
}
