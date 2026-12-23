<?php

declare(strict_types=1);

namespace Docs\Users\Profile\Email;

// #region users-and-access/profile/2
use App\Models\User;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Halogen\Schema\Status;
use Illuminate\Container\Attributes\CurrentUser;
use Illuminate\Database\Query\Builder;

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
            TextInput::make($data->email)
                ->email()
                ->required()
                ->maxLength(255)
                ->uniqueInWhere((new Columns(User::class))->email, fn (Builder $query): Builder => $query->where('id', '!=', $this->user?->id)),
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
        $this->user?->forceFill([
            'name' => $data->name,
            'email' => $data->email,
            // Nobody has shown yet that a changed address is theirs.
            'email_verified_at' => $data->email === $this->user->email ? $this->user->email_verified_at : null,
        ])->save();

        return Notification::make('Profile saved.')->status(Status::Success);
    }
}
// #endregion users-and-access/profile/2
