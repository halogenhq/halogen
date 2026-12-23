<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Harbour;

use Halogen\Accounts\EmailChange;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Illuminate\Support\Facades\Auth;
use RuntimeException;

/** @extends FormPage<ProfileData> */
final class ProfilePage extends FormPage
{
    public static bool $fails = false;

    protected string $data = ProfileData::class;

    public function ability(): string
    {
        return 'enter-harbour';
    }

    public function form(Columns $columns): Form
    {
        return Form::make([
            TextInput::make($columns->name)->required(),
            TextInput::make($columns->email)->email()->required(),
            TextInput::make($columns->input('current_password'))->password()->currentPassword(),
        ]);
    }

    public function mount(): ProfileData
    {
        $sailor = $this->sailor();

        return new ProfileData($sailor->name, $sailor->email);
    }

    public function submit(Input $data): ?Notification
    {
        $sailor = $this->sailor();
        EmailChange::request($sailor, $data->email);
        $sailor->update(['name' => $data->name]);
        if (self::$fails) {
            throw new RuntimeException('The disk is full.');
        }

        return null;
    }

    private function sailor(): Sailor
    {
        return Sailor::query()->findOrFail(Auth::id());
    }
}
