<?php

declare(strict_types=1);

namespace Halogen\Settings\Tests;

use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Settings\SettingsPage;

/** @extends SettingsPage<PaymentSettings> */
final class PaymentsPage extends SettingsPage
{
    protected string $data = PaymentSettings::class;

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
            TextInput::make($settings->provider)->required(),
            Select::enum($settings->mode),
            TextInput::make($settings->api_key)->password(),
            TextInput::make($settings->note)->nullable(),
            DateTimePicker::make($settings->starts_at),
        ]);
    }
}
