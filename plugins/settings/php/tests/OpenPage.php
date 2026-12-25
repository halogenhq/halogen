<?php

declare(strict_types=1);

namespace Halogen\Settings\Tests;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Settings\SettingsPage;

/**
 * Shows a secret, which the plugin refuses.
 *
 * @extends SettingsPage<PaymentSettings>
 */
final class OpenPage extends SettingsPage
{
    protected string $data = PaymentSettings::class;

    public function ability(): string
    {
        return 'open-admin';
    }

    public function form(Columns $settings): Form
    {
        return Form::make([TextInput::make($settings->webhook_secret)]);
    }
}
