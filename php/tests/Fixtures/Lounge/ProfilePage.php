<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Lounge;

use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Illuminate\Support\Facades\Auth;
use RuntimeException;

use function Halogen\Form\field;

/** @extends FormPage<ProfileData> */
final class ProfilePage extends FormPage
{
    public static bool $fails = false;

    protected string $data = ProfileData::class;

    public function ability(): string
    {
        return 'open-lounge';
    }

    public function form(Columns $columns): Form
    {
        return Form::make([
            TextInput::make($columns->name)->required(),
            TextInput::make($columns->email)->email()->required(),
            TextInput::make($columns->input('current_password'))->password()->currentPassword()
                ->requiredWhen(field($columns->email)->eq(self::patron()->email ?? '')->not()),
            FileUpload::make($columns->avatar)->image()->directory('avatars')->storeFileNamesIn($columns->avatar_name),
        ]);
    }

    public function mount(): ProfileData
    {
        $patron = self::patron() ?? throw new RuntimeException;

        return new ProfileData($patron->name, $patron->email, $patron->avatar, $patron->avatar_name);
    }

    public function submit(Input $data): ?Notification
    {
        $patron = Patron::query()->findOrFail(Auth::id());
        $patron->fill(['name' => $data->name, 'email' => $data->email, 'avatar' => $data->avatar, 'avatar_name' => $data->avatar_name]);
        if ($patron->isDirty('email')) {
            $patron->email_verified_at = null;
        }
        $patron->save();
        if (self::$fails) {
            throw new RuntimeException('The disk is full.');
        }

        return null;
    }

    private static function patron(): ?Patron
    {
        $user = Auth::user();

        return $user instanceof Patron ? $user : null;
    }
}
