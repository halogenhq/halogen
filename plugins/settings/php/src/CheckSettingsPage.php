<?php

declare(strict_types=1);

namespace Halogen\Settings;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;

/** @extends SettingsPage<CheckSettingsGroup> */
final class CheckSettingsPage extends SettingsPage
{
    protected string $data = CheckSettingsGroup::class;

    public function ability(): string
    {
        return 'viewCheckSettings';
    }

    public function form(Columns $settings): Form
    {
        return Form::make([TextInput::make($settings->name)]);
    }
}
