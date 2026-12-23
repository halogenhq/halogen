<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Ledger;

use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Illuminate\Support\Facades\Cache;

/** @extends FormPage<Settings> */
final class SettingsPage extends FormPage
{
    protected string $data = Settings::class;

    public function ability(): string
    {
        return 'open-admin';
    }

    public function form(Columns $columns): Form
    {
        return Form::make([TextInput::make($columns->name)->required(), TextInput::make($columns->token)->password()]);
    }

    public function mount(): Settings
    {
        return new Settings(Cache::string('settings.name', 'The Ledger'), null);
    }

    public function submit(Input $data): ?Notification
    {
        Cache::forever('settings.name', $data->name);
        if ($data->name === 'Broken') {
            throw new \RuntimeException('No disk.');
        }

        return null;
    }
}
