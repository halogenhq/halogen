<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Vault;

use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Illuminate\Support\Facades\Auth;

/** @extends FormPage<ProfileData> */
final class ProfilePage extends FormPage
{
    protected string $data = ProfileData::class;

    public function ability(): string
    {
        return 'open-vault';
    }

    public function form(Columns $columns): Form
    {
        return Form::make([TextInput::make($columns->name)->required()]);
    }

    public function mount(): ProfileData
    {
        return new ProfileData(Keeper::query()->findOrFail(Auth::id())->name);
    }

    public function submit(Input $data): ?Notification
    {
        Keeper::query()->findOrFail(Auth::id())->update(['name' => $data->name]);

        return null;
    }
}
