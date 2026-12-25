<?php

declare(strict_types=1);

namespace Docs\Users\Profile;

// #region users-and-access/profile/profile-page
use App\Models\User;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Halogen\Schema\Status;
use Illuminate\Container\Attributes\CurrentUser;

/** @extends FormPage<ProfileData> */
final class ProfilePage extends FormPage
{
    protected string $data = ProfileData::class;

    public function __construct(#[CurrentUser] private readonly ?User $user) {}

    public function ability(): string
    {
        return 'open-admin';
    }

    public function form(Columns $data): Form
    {
        return Form::make([TextInput::make($data->name)->required()->maxLength(255)]);
    }

    public function mount(): ?ProfileData
    {
        return $this->user === null ? null : new ProfileData($this->user->name);
    }

    public function submit(Input $data): Notification
    {
        $this->user?->forceFill(['name' => $data->name])->save();

        return Notification::make('Profile saved.')->status(Status::Success);
    }
}
// #endregion users-and-access/profile/profile-page
