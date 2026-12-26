<?php

declare(strict_types=1);

namespace Halogen\Settings\Tests;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Settings\SettingsPage;

/** @extends SettingsPage<StoreSettings> */
final class StorePage extends SettingsPage
{
    protected string $data = StoreSettings::class;

    public function ability(): string
    {
        return 'viewPayments';
    }

    public function submitAbility(): string
    {
        return 'managePayments';
    }

    public function form(Columns $settings): Form
    {
        return Form::make([
            TextInput::make($settings->theme)->required(),
            TextInput::make($settings->token)->password(),
        ]);
    }
}
