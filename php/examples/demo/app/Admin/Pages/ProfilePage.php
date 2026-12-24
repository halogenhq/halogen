<?php

declare(strict_types=1);

namespace App\Admin\Pages;

use App\Models\User;
use Halogen\Accounts\EmailChange;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Files\FileVisibility;
use Halogen\Form\AiAccess;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\Radio;
use Halogen\Form\Section;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Halogen\Schema\Status;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Container\Attributes\CurrentUser;
use Illuminate\Support\Str;

use function Halogen\Form\field;

/** @extends FormPage<ProfileData> */
final class ProfilePage extends FormPage
{
    protected string $data = ProfileData::class;

    public function __construct(#[CurrentUser] private readonly ?User $user) {}

    public function slug(): string
    {
        return 'profile';
    }

    public function title(): string
    {
        return __('Profile');
    }

    public function ability(): string
    {
        return 'view-panel';
    }

    public function form(Columns $profile): Form
    {
        return Form::make([
            Section::make(__('Account'))->aside()->columns(2)->schema([
                TextInput::make($profile->name)->required()->maxLength(255),
                TextInput::make($profile->email)->email()->required()->maxLength(255),
                TextInput::make($profile->input('current_password'))
                    ->password()
                    ->currentPassword()
                    ->revealable()
                    ->helperText(__('Needed to change your email address.'))
                    ->requiredWhen(field($profile->email)->eq($this->user->email ?? '')->not()),
            ]),
            Section::make(__('About you'))->aside()->schema([
                // The website shows it, so its URL is public.
                FileUpload::make($profile->avatar)
                    ->label(__('Portrait'))
                    ->avatar()
                    ->circleCropper()
                    ->disk('public')
                    ->directory('avatars')
                    ->visibility(FileVisibility::Public)
                    ->maxSize(1_024),
                Textarea::make($profile->bio)->rows(3)->maxLength(500)->helperText(__('Printed under your articles.')),
                // A reader finds their language by its own name.
                Radio::make($profile->locale)->label(__('Language'))->options(['en' => 'English', 'vi' => 'Tiếng Việt'])->required()->inline(),
            ]),
            // The tokens with which a colleague's scripts work in the newsroom as them, and the apps that they connected.
            AiAccess::make(),
        ]);
    }

    public function mount(): ?ProfileData
    {
        return $this->user === null ? null : new ProfileData($this->user->name, $this->user->email, $this->user->avatar, $this->user->bio, $this->user->locale);
    }

    public function submit(Input $data): Notification
    {
        if ($this->user === null) {
            throw new AuthorizationException;
        }
        // The address logs them in and receives their password resets, so it changes once its owner opens a link.
        EmailChange::request($this->user, Str::lower($data->email));
        $this->user->forceFill(['name' => $data->name, 'avatar' => $data->avatar, 'bio' => $data->bio, 'locale' => $data->locale])->save();

        return Notification::make(__('Profile saved.'))->status(Status::Success);
    }
}
