<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Portal;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Tests\Fixtures\Vault\ProfileData;
use Illuminate\Support\Facades\Auth;

/** @extends FormPage<ProfileData> */
final class ProfilePage extends FormPage
{
    protected string $data = ProfileData::class;

    public function ability(): string
    {
        return 'open-portal';
    }

    public function headerActions(): array
    {
        return [CloseOrders::class];
    }

    public function form(Columns $columns): Form
    {
        return Form::make([TextInput::make($columns->name)->required()]);
    }

    public function mount(): ProfileData
    {
        return new ProfileData(Customer::query()->findOrFail(Auth::id())->name);
    }

    public function submit(ProfileData $data): void
    {
        Customer::query()->findOrFail(Auth::id())->update(['name' => $data->name]);
    }
}
