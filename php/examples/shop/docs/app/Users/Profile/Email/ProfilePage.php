<?php

declare(strict_types=1);

namespace Docs\Users\Profile\Email;

// #region users-and-access/profile/2
use App\Models\User;
use Halogen\Accounts\EmailChange;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Halogen\Schema\Status;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Container\Attributes\CurrentUser;

use function Halogen\Form\field;

/** @extends FormPage<ProfileData> */
final class ProfilePage extends FormPage
{
    protected string $data = ProfileData::class;

    public function __construct(#[CurrentUser] private readonly ?User $user) {}

    public function ability(): string
    {
        return 'view-panel';
    }

    public function form(Columns $data): Form
    {
        return Form::make([
            TextInput::make($data->name)->required()->maxLength(255),
            TextInput::make($data->email)->email()->required()->maxLength(255),
            TextInput::make($data->input('current_password'))
                ->password()
                ->currentPassword()
                ->hint('Needed to change your email address.')
                ->requiredWhen(field($data->email)->eq($this->user->email ?? '')->not()),
        ]);
    }

    public function mount(): ?ProfileData
    {
        return $this->user === null ? null : new ProfileData($this->user->name, $this->user->email);
    }

    public function submit(Input $data): Notification
    {
        if ($this->user === null) {
            throw new AuthorizationException;
        }
        EmailChange::request($this->user, $data->email);
        $this->user->forceFill(['name' => $data->name])->save();

        return Notification::make('Profile saved.')->status(Status::Success);
    }
}
// #endregion users-and-access/profile/2
