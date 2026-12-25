<?php

declare(strict_types=1);

namespace Docs\CustomPages\Store;

// #region panels/pages/settings-store
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Halogen\Schema\Icon;

/** @extends FormPage<StoreSettings> */
final class SettingsPage extends FormPage
{
    protected string $data = StoreSettings::class;

    public function __construct(private readonly SettingsStore $store) {}

    public function ability(): string
    {
        return 'open-admin';
    }

    public function submitAbility(): string
    {
        return 'change-settings';
    }

    public function navigationIcon(): Icon
    {
        return Icon::Settings;
    }

    public function form(Columns $settings): Form
    {
        return Form::make([
            TextInput::make($settings->store_name)->required()->maxLength(100),
            TextInput::make($settings->support_email)->email()->required(),
            TextInput::make($settings->payment_gateway_key)
                ->nullable()
                ->password()
                ->helperText('Leave it blank to keep the current key.'),
        ]);
    }

    public function mount(): StoreSettings
    {
        return $this->store->load();
    }

    public function version(): string
    {
        return $this->store->version();
    }

    public function submit(Input $data): ?Notification
    {
        $this->store->save($data);

        return null;
    }
}
// #endregion panels/pages/settings-store
