<?php

declare(strict_types=1);

namespace Docs\Integrations;

use App\Models\User;
use Docs\Users\Profile\ProfileData;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\AiAccess;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Illuminate\Container\Attributes\CurrentUser;

/** @extends FormPage<ProfileData> */
final class ProfilePage extends FormPage
{
    protected string $data = ProfileData::class;

    public function __construct(#[CurrentUser] private readonly ?User $user) {}

    public function ability(): string
    {
        return 'view-panel';
    }

    // #region integrations/access/4
    public function form(Columns $data): Form
    {
        return Form::make([
            TextInput::make($data->name)->required()->maxLength(255),
            AiAccess::make(),
        ]);
    }
    // #endregion integrations/access/4

    public function mount(): ?ProfileData
    {
        return $this->user === null ? null : new ProfileData($this->user->name);
    }

    public function submit(Input $data): Notification
    {
        $this->user?->forceFill(['name' => $data->name])->save();

        return Notification::make('Profile saved.');
    }
}
