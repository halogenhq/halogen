<?php

declare(strict_types=1);

namespace Docs\Panels;

use Docs\CustomPages\Store\SettingsStore;
use Docs\CustomPages\Store\StoreSettings;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;

/** @extends FormPage<StoreSettings> */
class SettingsPage extends FormPage
{
    protected string $data = StoreSettings::class;

    public function __construct(private readonly SettingsStore $store) {}

    public function ability(): string
    {
        return 'view-panel';
    }

    public function form(Columns $settings): Form
    {
        return Form::make([TextInput::make($settings->store_name)->required()->maxLength(100)]);
    }

    public function mount(): StoreSettings
    {
        return $this->store->load();
    }

    public function submit(Input $data): ?Notification
    {
        $this->store->save($data);

        return null;
    }
}
